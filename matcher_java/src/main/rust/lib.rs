//! JNI bindings for the Matcher engine. Text is passed as UTF-8 bytes.

use std::ptr;

use jni::{
    Env, EnvUnowned,
    errors::{Error as JniError, Result as JniResult, ThrowRuntimeExAndDefault},
    objects::{JByteArray, JClass, JObject, JObjectArray},
    sys::{jboolean, jbooleanArray, jlong, jlongArray, jobject, jobjectArray, jvalue},
};
use matcher_rs::{Match, Matcher, MatcherBuilder, MatcherError, RuleKind};

fn decode_text(env: &Env<'_>, bytes: &JByteArray<'_>) -> JniResult<String> {
    String::from_utf8(env.convert_byte_array(bytes)?)
        .map_err(|e| JniError::ParseFailed(e.to_string()))
}

fn decode_texts(env: &mut Env<'_>, array: &JObjectArray<'_>) -> JniResult<Vec<String>> {
    let mut texts = Vec::with_capacity(array.len(env)?);
    for i in 0..array.len(env)? {
        let element = array.get_element(env, i)?;
        // The Java signature guarantees each element is a byte array.
        let bytes = unsafe { JByteArray::from_raw(env, element.into_raw()) };
        texts.push(decode_text(env, &bytes)?);
        env.delete_local_ref(bytes);
    }
    Ok(texts)
}

// The Java wrapper holds a read lock until this callback returns.
fn with_matcher<R>(pointer: jlong, action: impl FnOnce(&Matcher) -> R) -> R {
    assert_ne!(pointer, 0);
    let matcher = unsafe { &*(pointer as *const Matcher) };
    action(matcher)
}

fn take_text(bytes: &[u8]) -> JniResult<(&str, &[u8])> {
    let (header, tail) = bytes
        .split_at_checked(4)
        .ok_or_else(|| JniError::ParseFailed("truncated length".into()))?;
    let len = u32::from_be_bytes(header.try_into().unwrap()) as usize;
    let (text, tail) = tail
        .split_at_checked(len)
        .ok_or_else(|| JniError::ParseFailed("truncated text".into()))?;
    let text = std::str::from_utf8(text).map_err(|e| JniError::ParseFailed(e.to_string()))?;
    Ok((text, tail))
}

fn decode_packed(bytes: &[u8]) -> JniResult<Vec<&str>> {
    let mut rest = bytes;
    let mut texts = Vec::new();
    while !rest.is_empty() {
        let (text, tail) = take_text(rest)?;
        texts.push(text);
        rest = tail;
    }
    Ok(texts)
}

fn append_match(values: &mut Vec<jlong>, hit: Match) {
    values.extend([hit.id as jlong, hit.start as jlong, hit.end as jlong]);
}

// Explicit wire codes are independent of declaration order. Java's mirror is
// checked against this table when running the workspace tests.
macro_rules! operations {
    ($($op:ident = $code:literal => $name:ident),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq)]
        #[repr(i32)]
        enum Operation { $($op = $code),+ }

        impl TryFrom<i32> for Operation {
            type Error = JniError;

            fn try_from(value: i32) -> JniResult<Self> {
                match value {
                    $($code => Ok(Self::$op),)+
                    _ => Err(JniError::ParseFailed("invalid query operation".into())),
                }
            }
        }

        #[cfg(test)]
        const OPERATIONS: &[(&str, i32)] = &[$((stringify!($name), $code)),+];
    };
}

operations! {
    FindAny = 0 => FIND_ANY,
    MatchIds = 1 => MATCH_IDS,
    Find = 2 => FIND,
    FindAll = 3 => FIND_ALL,
}

fn query(matcher: &Matcher, text: &str, operation: i32) -> JniResult<Vec<jlong>> {
    let mut values = Vec::new();
    match Operation::try_from(operation)? {
        Operation::FindAny => values.extend(matcher.find_any(text).map(jlong::from)),
        Operation::MatchIds => values.extend(matcher.match_ids(text).into_iter().map(jlong::from)),
        Operation::Find => {
            if let Some(hit) = matcher.find(text) {
                append_match(&mut values, hit);
            }
        }
        Operation::FindAll => {
            for hit in matcher.find_all(text) {
                append_match(&mut values, hit);
            }
        }
    }
    Ok(values)
}

fn longs(env: &mut Env<'_>, values: &[jlong]) -> JniResult<jlongArray> {
    let array = env.new_long_array(values.len())?;
    array.set_region(env, 0, values)?;
    Ok(array.into_raw())
}

fn long_rows(env: &mut Env<'_>, rows: &[Vec<jlong>]) -> JniResult<jobjectArray> {
    let class = env.find_class(jni::jni_str!("[J"))?;
    let outer = env.new_object_array(rows.len() as i32, &class, JObject::null())?;
    for (i, row) in rows.iter().enumerate() {
        let array = env.new_long_array(row.len())?;
        array.set_region(env, 0, row)?;
        outer.set_element(env, i, &array)?;
        env.delete_local_ref(array);
    }
    Ok(outer.into_raw())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_serialize<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
) -> jni::sys::jbyteArray {
    env.with_env(|env| -> JniResult<_> {
        let bytes = with_matcher(pointer, sonic_rs::to_vec)
            .map_err(|e| JniError::ParseFailed(e.to_string()))?;
        Ok(env.byte_array_from_slice(&bytes)?.into_raw())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

fn finish_build(env: &mut Env<'_>, result: Result<Matcher, MatcherError>) -> JniResult<jlong> {
    match result {
        Ok(matcher) => Ok(Box::into_raw(Box::new(matcher)) as jlong),
        Err(error) => {
            let class = match error {
                MatcherError::AutomatonBuild { .. } => {
                    jni::jni_str!("java/lang/IllegalStateException")
                }
                _ => jni::jni_str!("java/lang/IllegalArgumentException"),
            };
            env.throw_new(class, jni::strings::JNIString::from(error.to_string()))?;
            Ok(0)
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_create<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    bytes: JByteArray<'local>,
) -> jlong {
    env.with_env(|env| -> JniResult<_> {
        let bytes = env.convert_byte_array(bytes)?;
        let builder = sonic_rs::from_slice::<MatcherBuilder<'static>>(&bytes).map_err(|e| {
            MatcherError::InvalidTable {
                reason: e.to_string(),
            }
        });
        finish_build(env, builder.and_then(MatcherBuilder::build))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

// The packed format is internal to the Java builder. Strings remain borrowed
// until compilation finishes.
fn decode_rules(mut bytes: &[u8]) -> JniResult<MatcherBuilder<'_>> {
    let mut builder = MatcherBuilder::new();
    let invalid = || JniError::ParseFailed("invalid packed rule".into());
    while !bytes.is_empty() {
        let (header, rest) = bytes.split_at_checked(7).ok_or_else(invalid)?;
        let id = u32::from_be_bytes(header[0..4].try_into().unwrap());
        let bits = u16::from_be_bytes(header[4..6].try_into().unwrap());
        let (text, rest) = take_text(rest)?;
        let kind = match header[6] {
            0 => RuleKind::Expression,
            1 => RuleKind::Literal,
            _ => return Err(invalid()),
        };
        builder = builder.add_raw(id, bits, kind, text);
        bytes = rest;
    }
    Ok(builder)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_createRules<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    bytes: JByteArray<'local>,
) -> jlong {
    env.with_env(|env| -> JniResult<_> {
        let bytes = env.convert_byte_array(bytes)?;
        finish_build(env, decode_rules(&bytes)?.build())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_destroy<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
) {
    if pointer != 0 {
        unsafe { drop(Box::from_raw(pointer as *mut Matcher)) };
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_isMatch<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JByteArray<'local>,
) -> jboolean {
    env.with_env(|env| -> JniResult<_> {
        let text = decode_text(env, &bytes)?;
        Ok(with_matcher(pointer, |matcher| matcher.is_match(&text)))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_batchIsMatch<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JObjectArray<'local>,
) -> jbooleanArray {
    env.with_env(|env| -> JniResult<_> {
        let texts = decode_texts(env, &bytes)?;
        let refs: Vec<_> = texts.iter().map(String::as_str).collect();
        batch_bools(env, &refs, pointer)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_query<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JByteArray<'local>,
    operation: i32,
) -> jlongArray {
    env.with_env(|env| -> JniResult<_> {
        let text = decode_text(env, &bytes)?;
        let values = with_matcher(pointer, |matcher| query(matcher, &text, operation))?;
        longs(env, &values)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_batchQuery<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JObjectArray<'local>,
    operation: i32,
) -> jobjectArray {
    env.with_env(|env| -> JniResult<_> {
        let texts = decode_texts(env, &bytes)?;
        let refs: Vec<_> = texts.iter().map(String::as_str).collect();
        let rows = with_matcher(pointer, |matcher| batch_rows(matcher, &refs, operation))?;
        long_rows(env, &rows)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

fn batch_rows(matcher: &Matcher, refs: &[&str], operation: i32) -> JniResult<Vec<Vec<jlong>>> {
    let rows = match Operation::try_from(operation)? {
        Operation::MatchIds => matcher
            .batch_match_ids(refs)
            .into_iter()
            .map(|ids| ids.into_iter().map(jlong::from).collect())
            .collect(),
        Operation::Find => matcher
            .batch_find(refs)
            .into_iter()
            .map(|hit| {
                let mut row = Vec::new();
                if let Some(hit) = hit {
                    append_match(&mut row, hit);
                }
                row
            })
            .collect(),
        Operation::FindAll => matcher
            .batch_find_all(refs)
            .into_iter()
            .map(|hits| {
                let mut row = Vec::new();
                for hit in hits {
                    append_match(&mut row, hit);
                }
                row
            })
            .collect(),
        _ => return Err(JniError::ParseFailed("invalid query operation".into())),
    };
    Ok(rows)
}

fn batch_any(matcher: &Matcher, refs: &[&str]) -> Vec<jlong> {
    matcher
        .batch_find_any(refs)
        .into_iter()
        .map(|id| id.map_or(-1, jlong::from))
        .collect()
}

fn batch_bools(env: &mut Env<'_>, refs: &[&str], pointer: jlong) -> JniResult<jbooleanArray> {
    let values = with_matcher(pointer, |matcher| matcher.batch_is_match(refs));
    let array = env.new_boolean_array(values.len())?;
    array.set_region(env, 0, &values)?;
    Ok(array.into_raw())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_batchIsMatchPacked<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JByteArray<'local>,
) -> jbooleanArray {
    env.with_env(|env| -> JniResult<_> {
        let bytes = env.convert_byte_array(bytes)?;
        batch_bools(env, &decode_packed(&bytes)?, pointer)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_batchQueryPacked<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JByteArray<'local>,
    operation: i32,
) -> jobjectArray {
    env.with_env(|env| -> JniResult<_> {
        let bytes = env.convert_byte_array(bytes)?;
        let refs = decode_packed(&bytes)?;
        let rows = with_matcher(pointer, |matcher| batch_rows(matcher, &refs, operation))?;
        long_rows(env, &rows)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_batchFindAny<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JObjectArray<'local>,
) -> jlongArray {
    env.with_env(|env| -> JniResult<_> {
        let texts = decode_texts(env, &bytes)?;
        let refs: Vec<_> = texts.iter().map(String::as_str).collect();
        let values = with_matcher(pointer, |matcher| batch_any(matcher, &refs));
        longs(env, &values)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_batchFindAnyPacked<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    bytes: JByteArray<'local>,
) -> jlongArray {
    env.with_env(|env| -> JniResult<_> {
        let bytes = env.convert_byte_array(bytes)?;
        let refs = decode_packed(&bytes)?;
        let values = with_matcher(pointer, |matcher| batch_any(matcher, &refs));
        longs(env, &values)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_matcherjava_MatcherJava_rule<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    pointer: jlong,
    id: jlong,
) -> jobject {
    env.with_env(|env| -> JniResult<_> {
        let Some(rule) = with_matcher(pointer, |matcher| {
            matcher.rule(id as u32).map(|rule| {
                (
                    rule.id,
                    rule.transform,
                    rule.kind == RuleKind::Literal,
                    rule.text.to_owned(),
                )
            })
        }) else {
            return Ok(ptr::null_mut());
        };
        let (id, transform, literal, text) = rule;
        let text = env.new_string(text)?;
        let raw = <jni::objects::JString as AsRef<JObject>>::as_ref(&text).as_raw();
        let class = env.find_class(jni::jni_str!("com/matcherjava/extensiontypes/Rule"))?;
        let init = env.get_method_id(
            &class,
            jni::jni_str!("<init>"),
            jni::jni_sig!("(JIZLjava/lang/String;)V"),
        )?;
        let object = unsafe {
            env.new_object_unchecked(
                &class,
                init,
                &[
                    jvalue { j: id as jlong },
                    jvalue {
                        i: transform.bits() as i32,
                    },
                    jvalue { z: literal },
                    jvalue { l: raw },
                ],
            )
        }?;
        env.delete_local_ref(text);
        env.delete_local_ref(class);
        Ok(object.into_raw())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_rule_kind_tags() {
        // The Java Codec writes these fixed tags independently of enum order.
        let bytes = [
            0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 3, b'a', b'&', b'b', 0, 0, 0, 2, 0, 0, 1, 0, 0, 0, 3,
            b'a', b'&', b'b',
        ];
        let matcher = decode_rules(&bytes).unwrap().build().unwrap();
        assert_eq!(matcher.rule(1).unwrap().kind, RuleKind::Expression);
        assert_eq!(matcher.rule(2).unwrap().kind, RuleKind::Literal);
        assert!(matcher.is_match("a b"));
        assert_eq!(matcher.match_ids("a b"), vec![1]);
        assert!(decode_rules(&[0, 0, 0, 1, 0, 0, 2, 0, 0, 0, 0]).is_err());
    }

    #[test]
    fn java_wire_declarations_match_rust() {
        let flags = include_str!("../java/com/matcherjava/extensiontypes/Transform.java");
        let declarations = flags
            .lines()
            .map(str::trim)
            .filter_map(|line| line.strip_prefix("public static final int "))
            .collect::<Vec<_>>();
        assert_eq!(declarations.len(), matcher_rs::Transform::FLAGS.len());
        for &(name, flag) in matcher_rs::Transform::FLAGS {
            let expected = format!("{name} = {};", flag.bits());
            assert!(declarations.contains(&expected.as_str()), "{expected}");
        }
        let kinds = include_str!("../java/com/matcherjava/extensiontypes/RuleKind.java");
        let members = kinds.split_once('{').unwrap().1.split_once('}').unwrap().0;
        let names = members.split(',').map(str::trim).collect::<Vec<_>>();
        assert_eq!(
            names,
            RuleKind::KINDS.map(|kind| kind.field_name().to_ascii_uppercase())
        );
        let source = include_str!("../java/com/matcherjava/MatcherJava.java");
        let (_, body) = source.split_once("enum Operation {").unwrap();
        let names = body
            .split_once(';')
            .unwrap()
            .0
            .split(',')
            .map(str::trim)
            .collect::<Vec<_>>();
        assert_eq!(names.len(), OPERATIONS.len());
        for &(name, code) in OPERATIONS {
            let expected = format!("{name}({code})");
            assert!(names.contains(&expected.as_str()), "{expected}");
        }
    }
}
