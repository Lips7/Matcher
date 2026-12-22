use std::fmt;

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, SeqAccess, Visitor},
    ser::SerializeMap,
};

use crate::{Matcher, Rule, RuleId, RuleKind, Transform};

impl Serialize for Rule<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut row = serializer.serialize_map(Some(3))?;
        row.serialize_entry("id", &self.id)?;
        row.serialize_entry("transform", &self.transform)?;
        let key = match self.kind {
            RuleKind::Literal => "literal",
            RuleKind::Expression => "expression",
        };
        row.serialize_entry(key, self.text)?;
        row.end()
    }
}

impl Serialize for Matcher {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.compiled.rules())
    }
}

struct Entry {
    id: RuleId,
    transform: Transform,
    kind: RuleKind,
    text: String,
}

impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_map(RuleFields)
    }
}

struct RuleFields;

impl<'de> Visitor<'de> for RuleFields {
    type Value = Entry;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a rule object with id, transform and either literal or expression")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Entry, M::Error> {
        let (mut id, mut transform, mut pattern) = (None, None, None);
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "id" if id.is_none() => id = Some(map.next_value()?),
                "transform" if transform.is_none() => transform = Some(map.next_value()?),
                "literal" if pattern.is_none() => {
                    pattern = Some((RuleKind::Literal, map.next_value()?))
                }
                "expression" if pattern.is_none() => {
                    pattern = Some((RuleKind::Expression, map.next_value()?))
                }
                "id" => return Err(M::Error::duplicate_field("id")),
                "transform" => return Err(M::Error::duplicate_field("transform")),
                "literal" | "expression" => {
                    return Err(M::Error::custom(
                        "expected exactly one of literal or expression",
                    ));
                }
                _ => {
                    return Err(M::Error::unknown_field(
                        &key,
                        &["id", "transform", "literal", "expression"],
                    ));
                }
            }
        }
        let (kind, text) =
            pattern.ok_or_else(|| M::Error::custom("missing literal or expression"))?;
        Ok(Entry {
            id: id.ok_or_else(|| M::Error::missing_field("id"))?,
            transform: transform.ok_or_else(|| M::Error::missing_field("transform"))?,
            kind,
            text,
        })
    }
}

impl<'de> Deserialize<'de> for Matcher {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(Rules)
    }
}

struct Rules;

impl<'de> Visitor<'de> for Rules {
    type Value = Matcher;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list of matcher rules")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut rows: A) -> Result<Matcher, A::Error> {
        let mut builder = Matcher::builder();
        while let Some(Entry {
            id,
            transform,
            kind,
            text,
        }) = rows.next_element()?
        {
            builder = match kind {
                RuleKind::Literal => builder.add_literal(id, transform, text),
                RuleKind::Expression => builder.add_rule(id, transform, text),
            };
        }
        builder.build().map_err(A::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_ambiguous_or_invalid_rules() {
        for json in [
            r#"[[1,0,"foo"]]"#,
            r#"[{"id":7,"transform":0,"literal":"a","expression":"b"}]"#,
            r#"[{"id":7,"transform":0,"literal":"a","literal":"b"}]"#,
            r#"[{"id":7,"transform":0,"literal":"a","expression":null}]"#,
            r#"[{"id":7,"transform":0}]"#,
            r#"[{"id":7,"transform":0,"literal":"a","extra":true}]"#,
            r#"[{"id":7,"transform":0,"literal":"a"},{"id":7,"transform":4,"expression":"b"}]"#,
            r#"[{"id":7,"transform":192,"literal":"a"}]"#,
            r#"{"1":{"7":"a"}}"#,
        ] {
            assert!(serde_json::from_str::<Matcher>(json).is_err(), "{json}");
        }
    }

    #[test]
    fn flat_rules_round_trip_in_id_order() {
        for transform in [0, 4] {
            let json = format!(
                r#"[{{"id":1,"transform":{transform},"literal":"a&b"}},{{"id":7,"transform":0,"expression":"c"}}]"#
            );
            let matcher: Matcher = serde_json::from_str(&json).unwrap();
            assert_eq!(serde_json::to_string(&matcher).unwrap(), json);
            assert_eq!(matcher.rule(1).unwrap().kind, RuleKind::Literal);
            assert_eq!(matcher.rule(7).unwrap().kind, RuleKind::Expression);
            assert!(!matcher.is_match("a b"));
        }
    }
}
