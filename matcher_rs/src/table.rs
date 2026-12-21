use std::{borrow::Cow, collections::HashMap, ops::Deref};

use crate::Transform;

/// A rule table that rejects repeated transformation keys and globally repeated
/// IDs during deserialization.
#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct RuleTableSerde<'a>(HashMap<Transform, HashMap<u32, Cow<'a, str>>>);

impl<'a> Deref for RuleTableSerde<'a> {
    type Target = HashMap<Transform, HashMap<u32, Cow<'a, str>>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "serde")]
mod deserialize {
    use std::{collections::HashSet, fmt, marker::PhantomData};

    use serde::de::{Deserialize, Deserializer, Error, MapAccess, Visitor};

    use super::*;

    struct TableVisitor<'a>(PhantomData<&'a str>);
    struct Bucket<'s, 'a>(&'s mut HashSet<u32>, PhantomData<&'a str>);

    impl<'de, 'a> serde::de::DeserializeSeed<'de> for Bucket<'_, 'a> {
        type Value = HashMap<u32, Cow<'a, str>>;

        fn deserialize<D: Deserializer<'de>>(
            self,
            deserializer: D,
        ) -> Result<Self::Value, D::Error> {
            deserializer.deserialize_map(self)
        }
    }

    impl<'de, 'a> Visitor<'de> for Bucket<'_, 'a> {
        type Value = HashMap<u32, Cow<'a, str>>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a map of unique rule IDs to expressions")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut result = HashMap::new();
            while let Some(id) = map.next_key::<u32>()? {
                if !self.0.insert(id) {
                    return Err(M::Error::custom(format!("duplicate rule ID {id}")));
                }
                result.insert(id, Cow::Owned(map.next_value::<String>()?));
            }
            Ok(result)
        }
    }

    impl<'de, 'a> Visitor<'de> for TableVisitor<'a> {
        type Value = RuleTableSerde<'a>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a map of transformations to rule maps")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut result = HashMap::new();
            let mut ids = HashSet::new();
            while let Some(transform) = map.next_key::<Transform>()? {
                if result.contains_key(&transform) {
                    return Err(M::Error::custom("duplicate transformation"));
                }
                let bucket = map.next_value_seed(Bucket(&mut ids, PhantomData))?;
                result.insert(transform, bucket);
            }
            Ok(RuleTableSerde(result))
        }
    }

    impl<'de, 'a> Deserialize<'de> for RuleTableSerde<'a> {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_map(TableVisitor(PhantomData))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn rejects_duplicates() {
            for json in [
                r#"{"1":{"7":"a","7":"b"}}"#,
                r#"{"1":{"7":"a"},"8":{"7":"b"}}"#,
                r#"{"1":{"7":"a"},"1":{"8":"b"}}"#,
            ] {
                assert!(serde_json::from_str::<RuleTableSerde<'_>>(json).is_err());
            }
        }

        #[test]
        fn accepts_distinct_rules() {
            let table: RuleTableSerde<'_> =
                serde_json::from_str(r#"{"1":{"7":"a"},"8":{"9":"b"}}"#).unwrap();
            assert_eq!(table[&Transform::NONE][&7], "a");
        }
    }
}
