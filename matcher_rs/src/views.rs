use std::fmt;

#[macro_use]
mod flags;
pub use flags::Transform;

impl Transform {
    pub fn checked(bits: u16) -> Result<Self, crate::MatcherError> {
        Self::from_bits(bits)
            .filter(|t| !t.is_empty())
            .map(Self::canonical)
            .ok_or(crate::MatcherError::InvalidTransform { bits })
    }

    pub(crate) fn canonical(self) -> Self {
        let mut steps = self - Self::NONE;
        if steps.contains(Self::ROMANIZE) {
            steps.remove(Self::ROMANIZE_CHAR);
        }
        if steps.is_empty() { Self::NONE } else { steps }
    }

    pub(crate) fn literal_pipeline(self) -> Self {
        (self - Self::DELETE).canonical()
    }
}

mod ascii;
mod buffer;
mod mapping;
pub(crate) use mapping::{may_change, required::Required};
mod pipeline;
mod prefix;
mod projection;

pub(crate) use ascii::ascii_uppercase;

// ASCII input must only be lowercased, and Unicode replacements must never
// introduce uppercase ASCII when the folded index searches a normalized view.
pub(crate) const NORMALIZE_ASCII_FOLD_SAFE: bool =
    mapping::NORMALIZE_ASCII_LOWERCASE_ONLY && mapping::NORMALIZE_NO_ASCII_UPPERCASE_OUTPUT;

pub(crate) use buffer::TextBuffer;
pub(crate) use prefix::{SharedPrefixes, SharedViews};
pub(crate) use projection::{Projected, ProjectionBuffer};

impl fmt::Display for Transform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (name, _)) in self.iter_names().enumerate() {
            if i != 0 {
                f.write_str("_")?;
            }
            for byte in name.bytes() {
                use std::fmt::Write;
                f.write_char(char::from(byte.to_ascii_lowercase()))?;
            }
        }
        Ok(())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Transform {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u16(self.bits())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Transform {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let bits = <u16 as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_bits(bits).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "invalid Transform bits: {bits:#04x} (unknown bits set)"
            ))
        })
    }
}

#[cfg(test)]
mod tests;
