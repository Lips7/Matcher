//! C bindings for matcher_rs. See matcher_c.h for ownership and input
//! contracts.
use std::{
    ffi::{CStr, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice,
};

use matcher_rs::{Match, Matcher, MatcherBuilder, Transform};

fn guard<T>(fallback: T, f: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(fallback)
}

unsafe fn decode<'a>(text: *const c_char) -> Option<&'a str> {
    if text.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(text) }.to_str().ok()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMatch {
    pub id: u32,
    pub start: usize,
    pub end: usize,
}
impl From<Match> for CMatch {
    fn from(m: Match) -> Self {
        Self {
            id: m.id,
            start: m.start,
            end: m.end,
        }
    }
}

#[repr(C)]
pub struct IdList {
    pub len: usize,
    pub items: *mut u32,
}
#[repr(C)]
pub struct MatchList {
    pub len: usize,
    pub items: *mut CMatch,
}
#[repr(C)]
pub struct CRule {
    pub id: u32,
    pub transform: u16,
    pub expression: *mut u8,
    pub expression_len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalId {
    pub found: bool,
    pub id: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMatch {
    pub found: bool,
    pub value: CMatch,
}

pub type CBuilder = MatcherBuilder<'static>;

fn array<T>(v: Vec<T>) -> *mut T {
    if v.is_empty() {
        return ptr::null_mut();
    }
    Box::into_raw(v.into_boxed_slice()) as *mut T
}
fn ids(v: Vec<u32>) -> IdList {
    IdList {
        len: v.len(),
        items: array(v),
    }
}
fn matches(v: Vec<Match>) -> MatchList {
    let v: Vec<CMatch> = v.into_iter().map(Into::into).collect();
    MatchList {
        len: v.len(),
        items: array(v),
    }
}
unsafe fn texts<'a>(p: *const *const c_char, n: usize) -> Option<Vec<&'a str>> {
    if n == 0 {
        return Some(Vec::new());
    }
    if p.is_null() || n > isize::MAX as usize / size_of::<*const c_char>() {
        return None;
    }
    unsafe { slice::from_raw_parts(p, n) }
        .iter()
        .map(|&s| unsafe { decode(s) })
        .collect()
}

#[unsafe(no_mangle)]
pub extern "C" fn matcher_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
#[unsafe(no_mangle)]
pub extern "C" fn matcher_builder_new() -> *mut CBuilder {
    guard(ptr::null_mut(), || Box::into_raw(Box::new(CBuilder::new())))
}
/// # Safety
/// Builder and expression must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_builder_add_rule(
    b: *mut CBuilder,
    id: u32,
    transform: u16,
    expression: *const c_char,
) -> bool {
    guard(false, || unsafe {
        let (Some(b), Some(s), Some(t)) = (
            b.as_mut(),
            decode(expression),
            Transform::checked(transform).ok(),
        ) else {
            return false;
        };
        *b = std::mem::take(b).add_rule(id, t, s.to_owned());
        true
    })
}
/// # Safety
/// Builder and literal must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_builder_add_literal(
    b: *mut CBuilder,
    id: u32,
    transform: u16,
    literal: *const c_char,
) -> bool {
    guard(false, || unsafe {
        let (Some(b), Some(s), Some(t)) = (
            b.as_mut(),
            decode(literal),
            Transform::checked(transform).ok(),
        ) else {
            return false;
        };
        *b = std::mem::take(b).add_literal(id, t, s.to_owned());
        true
    })
}

/// # Safety
/// Consumes a valid builder or accepts null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_builder_build(b: *mut CBuilder) -> *mut Matcher {
    guard(ptr::null_mut(), || unsafe {
        if b.is_null() {
            return ptr::null_mut();
        }
        Box::from_raw(b)
            .build()
            .map_or(ptr::null_mut(), |m| Box::into_raw(Box::new(m)))
    })
}
/// # Safety
/// Accepts null or an unconsumed builder.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_builder_free(b: *mut CBuilder) {
    guard((), || unsafe {
        if !b.is_null() {
            drop(Box::from_raw(b));
        }
    });
}
/// # Safety
/// JSON must be a valid C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_new(json: *const c_char) -> *mut Matcher {
    guard(ptr::null_mut(), || unsafe {
        let Some(json) = decode(json) else {
            return ptr::null_mut();
        };
        sonic_rs::from_str::<Matcher>(json).map_or(ptr::null_mut(), |m| Box::into_raw(Box::new(m)))
    })
}
/// # Safety
/// Accepts null or an owned matcher.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_free(m: *mut Matcher) {
    guard((), || unsafe {
        if !m.is_null() {
            drop(Box::from_raw(m));
        }
    });
}
/// # Safety
/// Matcher and text must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_is_match(m: *const Matcher, text: *const c_char) -> bool {
    guard(false, || unsafe {
        m.as_ref()
            .zip(decode(text))
            .is_some_and(|(m, s)| m.is_match(s))
    })
}
/// # Safety
/// Matcher, text and output must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_find_any(
    m: *const Matcher,
    text: *const c_char,
    out: *mut u32,
) -> bool {
    guard(false, || unsafe {
        if out.is_null() {
            return false;
        }
        let Some(id) = m
            .as_ref()
            .zip(decode(text))
            .and_then(|(m, s)| m.find_any(s))
        else {
            return false;
        };
        out.write(id);
        true
    })
}
/// # Safety
/// Matcher, text and output must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_find(
    m: *const Matcher,
    text: *const c_char,
    out: *mut CMatch,
) -> bool {
    guard(false, || unsafe {
        if out.is_null() {
            return false;
        }
        let Some(hit) = m.as_ref().zip(decode(text)).and_then(|(m, s)| m.find(s)) else {
            return false;
        };
        out.write(hit.into());
        true
    })
}
/// # Safety
/// Matcher and text must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_match_ids(m: *const Matcher, text: *const c_char) -> *mut IdList {
    guard(ptr::null_mut(), || unsafe {
        let Some((m, s)) = m.as_ref().zip(decode(text)) else {
            return ptr::null_mut();
        };
        Box::into_raw(Box::new(ids(m.match_ids(s))))
    })
}
/// # Safety
/// Matcher and text must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_find_all(
    m: *const Matcher,
    text: *const c_char,
) -> *mut MatchList {
    guard(ptr::null_mut(), || unsafe {
        let Some((m, s)) = m.as_ref().zip(decode(text)) else {
            return ptr::null_mut();
        };
        Box::into_raw(Box::new(matches(m.find_all(s))))
    })
}
/// # Safety
/// Matcher must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_rule(m: *const Matcher, id: u32) -> *mut CRule {
    guard(ptr::null_mut(), || unsafe {
        let Some(rule) = m.as_ref().and_then(|m| m.rule(id)) else {
            return ptr::null_mut();
        };
        let mut bytes = rule.expression.as_bytes().to_vec();
        let len = bytes.len();
        bytes.push(0);
        Box::into_raw(Box::new(CRule {
            id: rule.id,
            transform: rule.transform.bits(),
            expression: array(bytes),
            expression_len: len,
        }))
    })
}

macro_rules! batch {
    ($name:ident, $ty:ty, $method:ident, $convert:expr) => {
        /// # Safety
        /// Matcher and the array of C strings must be valid or null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            m: *const Matcher,
            p: *const *const c_char,
            n: usize,
        ) -> *mut $ty {
            guard(ptr::null_mut(), || unsafe {
                let Some((m, ss)) = m.as_ref().zip(texts(p, n)) else {
                    return ptr::null_mut();
                };
                array(m.$method(&ss).into_iter().map($convert).collect())
            })
        }
    };
}
batch!(matcher_batch_is_match, bool, batch_is_match, |x| x);
batch!(
    matcher_batch_find_any,
    OptionalId,
    batch_find_any,
    |x: Option<u32>| OptionalId {
        found: x.is_some(),
        id: x.unwrap_or_default()
    }
);
batch!(
    matcher_batch_find,
    OptionalMatch,
    batch_find,
    |x: Option<Match>| OptionalMatch {
        found: x.is_some(),
        value: x.map_or(
            CMatch {
                id: 0,
                start: 0,
                end: 0
            },
            Into::into
        )
    }
);
batch!(matcher_batch_match_ids, IdList, batch_match_ids, ids);
batch!(matcher_batch_find_all, MatchList, batch_find_all, matches);

unsafe fn free_array<T>(p: *mut T, n: usize) {
    if !p.is_null() {
        unsafe {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(p, n)));
        }
    }
}
/// # Safety
/// Pointer must be an owned result or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_id_list_free(p: *mut IdList) {
    guard((), || unsafe {
        if !p.is_null() {
            let l = Box::from_raw(p);
            free_array(l.items, l.len);
        }
    });
}
/// # Safety
/// Pointer must be an owned result or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_match_list_free(p: *mut MatchList) {
    guard((), || unsafe {
        if !p.is_null() {
            let l = Box::from_raw(p);
            free_array(l.items, l.len);
        }
    });
}
/// # Safety
/// Pointer must be an owned rule or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_rule_free(p: *mut CRule) {
    guard((), || unsafe {
        if !p.is_null() {
            let r = Box::from_raw(p);
            free_array(r.expression, r.expression_len + 1);
        }
    });
}
/// # Safety
/// Pointer and count must match a batch result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_bool_array_free(p: *mut bool, n: usize) {
    guard((), || unsafe { free_array(p, n) });
}
/// # Safety
/// Pointer and count must match a batch result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_optional_id_array_free(p: *mut OptionalId, n: usize) {
    guard((), || unsafe { free_array(p, n) });
}
/// # Safety
/// Pointer and count must match a batch result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_optional_match_array_free(p: *mut OptionalMatch, n: usize) {
    guard((), || unsafe { free_array(p, n) });
}
/// # Safety
/// Pointer and count must match a batch result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_id_lists_free(p: *mut IdList, n: usize) {
    guard((), || unsafe {
        if p.is_null() {
            return;
        }
        let lists = Box::from_raw(ptr::slice_from_raw_parts_mut(p, n));
        for l in lists.iter() {
            free_array(l.items, l.len);
        }
    });
}
/// # Safety
/// Pointer and count must match a batch result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_match_lists_free(p: *mut MatchList, n: usize) {
    guard((), || unsafe {
        if p.is_null() {
            return;
        }
        let lists = Box::from_raw(ptr::slice_from_raw_parts_mut(p, n));
        for l in lists.iter() {
            free_array(l.items, l.len);
        }
    });
}

/// Approximate owned matcher heap bytes.
/// # Safety
/// Matcher must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matcher_heap_bytes(m: *const Matcher) -> usize {
    guard(0, || unsafe { m.as_ref().map_or(0, Matcher::heap_bytes) })
}
