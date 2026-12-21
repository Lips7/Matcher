use std::{collections::HashSet, fmt};

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeSeed, Error, MapAccess, Visitor},
    ser::SerializeMap,
};

use super::{CompiledRule, RuleStore};
use crate::{Matcher, MatcherBuilder, RuleId, Transform};

// Serialize borrowed entries directly. Exact lengths also support binary formats.
struct Entries<I>(I);

impl<'a, I> Serialize for Entries<I>
where
    I: Clone + Iterator<Item = (RuleId, &'a str)>,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.clone())
    }
}

impl Serialize for Matcher {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.compiled.rules {
            RuleStore::Plain(_) => {
                let entries = self.compiled.rules().map(|rule| (rule.id, rule.expression));
                serializer.collect_map([(Transform::NONE, Entries(entries))])
            }
            RuleStore::General(rules) => {
                // The compiler stores general rules in (transform, id) order.
                let same = |a: &CompiledRule, b: &CompiledRule| a.transform == b.transform;
                let groups = rules.chunk_by(same);
                let mut table = serializer.serialize_map(Some(groups.clone().count()))?;
                for group in groups {
                    let entries = group.iter().map(|r| (r.id, r.expression.as_ref()));
                    table.serialize_entry(&group[0].transform, &Entries(entries))?;
                }
                table.end()
            }
        }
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
    fn serialization_uses_canonical_transform_and_id_order() {
        for (input, expected) in [
            (
                r#"{"1":{"8":"a","2":"zz","4":"|=b&c"}}"#,
                r#"{"1":{"2":"zz","4":"|=b&c","8":"a"}}"#,
            ),
            (
                r#"{"9":{"9":"z"},"1":{"7":"a|b"},"8":{"1":"a"}}"#,
                r#"{"1":{"7":"a|b"},"8":{"1":"a","9":"z"}}"#,
            ),
        ] {
            let matcher: Matcher = serde_json::from_str(input).unwrap();
            assert_eq!(serde_json::to_string(&matcher).unwrap(), expected);
            let restored: Matcher = serde_json::from_str(expected).unwrap();
            assert!(matcher.compiled.rules().eq(restored.compiled.rules()));
        }
    }

    #[test]
    fn round_trip_preserves_canonical_rules() {
        let matcher: Matcher =
            serde_json::from_str(r#"{"1":{"7":"a"},"5":{"9":"b\u0000"}}"#).unwrap();
        assert_eq!(matcher.rule(9).unwrap().transform, Transform::DELETE);
        let bytes = serde_json::to_vec(&matcher).unwrap();
        let other: Matcher = serde_json::from_slice(&bytes).unwrap();
        assert!(matcher.compiled.rules().eq(other.compiled.rules()));
        assert_eq!(other.compiled.rules().len(), 2);
    }
}
