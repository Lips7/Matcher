use std::fmt;

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeMap,
};

use crate::compiler::RuleSpec;
use crate::{Matcher, MatcherBuilder, Rule, RuleId, RuleKind, Transform};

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

/// A recognized key in a serialized rule or native binding dictionary.
pub enum RuleField {
    /// The caller-supplied rule ID.
    Id,
    /// The raw transform mask.
    Transform,
    /// The text field and its literal or expression interpretation.
    Text(RuleKind),
}

impl RuleField {
    /// Maps a field name to its role. Returns an error for an unknown key.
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

/// Writes accepted rules in ascending ID order. Each row preserves its
/// original text, entry point, numeric transform mask and ID. Compiled
/// indexes and thread-local query state are omitted.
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
/// Collects one table row in any field order before passing it to the builder.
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
    /// Records the ID once. A second ID is a structural error.
    pub fn id(&mut self, value: RuleId) -> Result<(), &'static str> {
        set_once(&mut self.id, value, "duplicate id")
    }

    /// Records the mask once. The compiler checks its bits during construction.
    pub fn transform(&mut self, value: u16) -> Result<(), &'static str> {
        set_once(&mut self.transform, value, "duplicate transform")
    }

    /// Records exactly one text field. Rejects repeated or mixed text keys.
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

    /// Appends a complete row or reports a missing field without changing the builder.
    pub fn append(self, builder: &mut MatcherBuilder<'static>) -> Result<(), &'static str> {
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

/// Decodes an owned rule table without compiling it. Malformed rows fail
/// during deserialization. Call [`MatcherBuilder::build`] separately to
/// handle validation and index construction errors as [`crate::MatcherError`].
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{MatcherBuilder, MatcherError};
///
/// let rows = r#"[{"id":1,"transform":65535,"literal":"bad mask"}]"#;
/// let builder: MatcherBuilder<'static> = serde_json::from_str(rows).unwrap();
/// assert!(matches!(builder.build(), Err(MatcherError::InvalidTransform { .. })));
/// ```
impl<'de> Deserialize<'de> for MatcherBuilder<'static> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self {
            rules: Vec::deserialize(deserializer)?,
        })
    }
}

/// Rebuilds a matcher from a sequence of rule objects with the `serde` feature.
///
/// Each object must contain `id`, `transform` and exactly one of `literal` or
/// `expression`. A malformed object fails the entire load. After decoding,
/// [`MatcherBuilder::build`](crate::MatcherBuilder::build) applies the same
/// validation and duplicate-ID policy as for manually constructed rules.
///
/// # Examples
///
/// Round-trip a dictionary with `serde_json`. Only the accepted definitions
/// are stored. The spelling of the original literal survives normalization.
///
/// ```rust
/// use matcher_rs::{Matcher, RuleKind};
///
/// let rows = r#"[{"id":1,"transform":4,"literal":"AT&T"}]"#;
/// let matcher: Matcher = serde_json::from_str(rows).unwrap();
/// assert_eq!(matcher.find_any("at&t"), Some(1));
/// let saved = serde_json::to_vec(&matcher).unwrap();
/// let restored: Matcher = serde_json::from_slice(&saved).unwrap();
/// let rule = restored.rule(1).unwrap();
/// assert_eq!(rule.kind, RuleKind::Literal);
/// assert_eq!(rule.text, "AT&T");
/// ```
impl<'de> Deserialize<'de> for Matcher {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        MatcherBuilder::deserialize(deserializer)?
            .build()
            .map_err(D::Error::custom)
    }
}
