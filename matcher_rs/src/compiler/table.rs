use std::fmt;

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeMap,
};

use super::RuleSpec;
#[cfg(feature = "bindings")]
use crate::MatcherError;
use crate::{Matcher, Rule, RuleId, RuleKind, Transform};

// Both native bindings use the same wire format for construction and snapshots.
#[cfg(feature = "bindings")]
impl Matcher {
    #[doc(hidden)]
    pub fn from_rules_json(bytes: &[u8]) -> Result<Self, MatcherError> {
        let rules = sonic_rs::from_slice(bytes).map_err(|error| MatcherError::InvalidTable {
            reason: error.to_string(),
        })?;
        crate::MatcherBuilder { rules }.build()
    }

    #[doc(hidden)]
    pub fn to_rules_json(&self) -> Result<Vec<u8>, sonic_rs::Error> {
        sonic_rs::to_vec(self)
    }
}

impl RuleKind {
    #[doc(hidden)]
    pub const KINDS: [Self; 2] = [Self::Literal, Self::Expression];

    #[doc(hidden)]
    pub const fn field_name(self) -> &'static str {
        match self {
            Self::Literal => "literal",
            Self::Expression => "expression",
        }
    }
}

pub enum RuleField {
    Id,
    Transform,
    Text(RuleKind),
}

impl RuleField {
    pub fn parse(key: &str) -> Result<Self, &'static str> {
        match key {
            "id" => Ok(Self::Id),
            "transform" => Ok(Self::Transform),
            _ => RuleKind::KINDS
                .into_iter()
                .find(|kind| kind.field_name() == key)
                .map(Self::Text)
                .ok_or("unknown rule field"),
        }
    }
}

impl Serialize for Rule<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut row = serializer.serialize_map(Some(3))?;
        row.serialize_entry("id", &self.id)?;
        row.serialize_entry("transform", &self.transform)?;
        row.serialize_entry(self.kind.field_name(), self.text)?;
        row.end()
    }
}

impl Serialize for Matcher {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.compiled.rules())
    }
}

impl<'de> Deserialize<'de> for RuleSpec<'static> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_map(RuleVisitor)
    }
}

// The transport reads typed values. This accumulator owns the row schema.
#[derive(Default)]
pub struct RuleFields {
    id: Option<RuleId>,
    transform: Option<u16>,
    pattern: Option<(RuleKind, String)>,
}

fn set_once<T>(slot: &mut Option<T>, value: T, error: &'static str) -> Result<(), &'static str> {
    if slot.is_some() {
        return Err(error);
    }
    *slot = Some(value);
    Ok(())
}

impl RuleFields {
    pub fn id(&mut self, value: RuleId) -> Result<(), &'static str> {
        set_once(&mut self.id, value, "duplicate id")
    }

    pub fn transform(&mut self, value: u16) -> Result<(), &'static str> {
        set_once(&mut self.transform, value, "duplicate transform")
    }

    pub fn text(&mut self, kind: RuleKind, value: String) -> Result<(), &'static str> {
        set_once(
            &mut self.pattern,
            (kind, value),
            "expected exactly one of literal or expression",
        )
    }

    fn finish(self) -> Result<RuleSpec<'static>, &'static str> {
        let (kind, text) = self.pattern.ok_or("missing literal or expression")?;
        Ok(RuleSpec {
            id: self.id.ok_or("missing id")?,
            transform: Transform(self.transform.ok_or("missing transform")?),
            kind,
            text: text.into(),
        })
    }

    #[cfg(feature = "bindings")]
    pub fn append(self, builder: &mut crate::MatcherBuilder<'static>) -> Result<(), &'static str> {
        builder.rules.push(self.finish()?);
        Ok(())
    }
}

struct RuleVisitor;

impl<'de> Visitor<'de> for RuleVisitor {
    type Value = RuleSpec<'static>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a rule object with id, transform and either literal or expression")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut row = RuleFields::default();
        while let Some(key) = map.next_key::<String>()? {
            match RuleField::parse(&key).map_err(M::Error::custom)? {
                RuleField::Id => row.id(map.next_value()?),
                RuleField::Transform => row.transform(map.next_value()?),
                RuleField::Text(kind) => row.text(kind, map.next_value()?),
            }
            .map_err(M::Error::custom)?;
        }
        row.finish().map_err(M::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Matcher {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::MatcherBuilder {
            rules: Vec::deserialize(deserializer)?,
        }
        .build()
        .map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_valid_rules_survive_a_round_trip() {
        let rows = r#"[
            {"id":9,"transform":0,"expression":"a~a"},
            {"id":9,"transform":0,"literal":"a~a"},
            {"id":9,"transform":4,"literal":"duplicate"},
            {"id":7,"transform":192,"literal":"bad flags"},
            {"id":8,"transform":512,"literal":"unknown flags"}
        ]"#;
        let m: Matcher = serde_json::from_str(rows).unwrap();
        assert_eq!(m.match_ids("a~a"), [9]);
        assert_eq!(
            serde_json::to_string(&m).unwrap(),
            r#"[{"id":9,"transform":0,"literal":"a~a"}]"#
        );
    }

    #[test]
    fn rejects_ambiguous_or_invalid_rules() {
        for json in [
            r#"[[1,0,"foo"]]"#,
            r#"[{"id":7,"transform":0,"literal":"a","expression":"b"}]"#,
            r#"[{"id":7,"transform":0,"literal":"a","literal":"b"}]"#,
            r#"[{"id":7,"transform":0,"literal":"a","expression":null}]"#,
            r#"[{"id":7,"transform":0}]"#,
            r#"[{"id":7,"transform":0,"literal":"a","extra":true}]"#,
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
