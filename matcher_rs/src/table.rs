use std::{collections::HashSet, fmt};

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeSeed, Error, MapAccess, Visitor},
};

use crate::{Matcher, MatcherBuilder, RuleId, RuleTable, Transform};

impl Serialize for Matcher {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut table = RuleTable::new();
        for rule in self.rules() {
            table
                .entry(rule.transform)
                .or_default()
                .insert(rule.id, rule.expression);
        }
        table.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Matcher {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Table)
    }
}

struct Table;

impl<'de> Visitor<'de> for Table {
    type Value = Matcher;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a map of transforms to rule maps")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Matcher, M::Error> {
        let mut builder = Matcher::builder();
        let mut seen = HashSet::new();
        while let Some(key) = map.next_key::<Transform>()? {
            if !seen.insert(key) {
                return Err(M::Error::custom("duplicate transformation"));
            }
            let transform = Transform::checked(key.bits()).map_err(M::Error::custom)?;
            builder = map.next_value_seed(Bucket { builder, transform })?;
        }
        builder.build().map_err(M::Error::custom)
    }
}

// Preserve repeated JSON keys until the compiler checks global ID uniqueness.
struct Bucket {
    builder: MatcherBuilder<'static>,
    transform: Transform,
}

impl<'de> DeserializeSeed<'de> for Bucket {
    type Value = MatcherBuilder<'static>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Bucket {
    type Value = MatcherBuilder<'static>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a map of rule IDs to expressions")
    }

    fn visit_map<M: MapAccess<'de>>(mut self, mut map: M) -> Result<Self::Value, M::Error> {
        while let Some((id, expression)) = map.next_entry::<RuleId, String>()? {
            self.builder = self.builder.add_rule(id, self.transform, expression);
        }
        Ok(self.builder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_duplicate_keys_and_invalid_empty_groups() {
        for json in [
            r#"{"1":{"7":"a","7":"b"}}"#,
            r#"{"1":{"7":"a"},"8":{"7":"b"}}"#,
            r#"{"1":{"7":"a"},"1":{"8":"b"}}"#,
            r#"{"0":{},"1":{"8":"b"}}"#,
            r#"{"1024":{},"1":{"8":"b"}}"#,
        ] {
            assert!(serde_json::from_str::<Matcher>(json).is_err(), "{json}");
        }
    }

    #[test]
    fn round_trip_preserves_canonical_rules() {
        let matcher: Matcher =
            serde_json::from_str(r#"{"1":{"7":"a"},"5":{"9":"b\u0000"}}"#).unwrap();
        assert_eq!(matcher.rule(9).unwrap().transform, Transform::DELETE);
        let bytes = serde_json::to_vec(&matcher).unwrap();
        let other: Matcher = serde_json::from_slice(&bytes).unwrap();
        assert!(matcher.rules().eq(other.rules()));
        assert_eq!(other.rules().len(), 2);
    }
}
