use std::fmt;

use bitflags::bitflags;

bitflags! {
    /// Ordered Unicode transformations on a rule's eligible text.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[allow(non_upper_case_globals)]
    pub struct Transform: u8 {
        const None = 0b00000001;
        const VariantNorm = 0b00000010;
        const Delete = 0b00000100;
        const Normalize = 0b00001000;
        const DeleteNormalize = 0b00001100;
        const VariantNormDeleteNormalize = 0b00001110;
        const Romanize = 0b00010000;
        const RomanizeChar = 0b00100000;
        const EmojiNorm = 0b01000000;
    }
}

impl Transform {
    pub const NONE: Self = Self::None;
    pub const VARIANT_NORM: Self = Self::VariantNorm;
    pub const DELETE: Self = Self::Delete;
    pub const NORMALIZE: Self = Self::Normalize;
    pub const DELETE_NORMALIZE: Self = Self::DeleteNormalize;
    pub const VARIANT_NORM_DELETE_NORMALIZE: Self = Self::VariantNormDeleteNormalize;
    pub const ROMANIZE: Self = Self::Romanize;
    pub const ROMANIZE_CHAR: Self = Self::RomanizeChar;
    pub const EMOJI_NORM: Self = Self::EmojiNorm;

    /// Removes `NONE` when any transformation is enabled.
    pub fn normalize(self) -> Self {
        if self != Self::None && self.contains(Self::None) {
            self - Self::None
        } else {
            self
        }
    }

    pub(crate) fn canonical(self) -> Self {
        let steps = self - Self::NONE;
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
        let mut first = true;
        for (name, _) in self.iter_names() {
            let name = match name {
                "None" => "none",
                "VariantNorm" => "variant_norm",
                "Delete" => "delete",
                "Normalize" => "normalize",
                "DeleteNormalize" => "delete_normalize",
                "VariantNormDeleteNormalize" => "variant_norm_delete_normalize",
                "Romanize" => "romanize",
                "RomanizeChar" => "romanize_char",
                "EmojiNorm" => "emoji_norm",
                _ => "unknown",
            };
            if !first {
                f.write_str("_")?;
            }
            f.write_str(name)?;
            first = false;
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
        serializer.serialize_u8(self.bits())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Transform {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let bits = <u8 as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_bits(bits).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "invalid Transform bits: {bits:#04x} (unknown bits set)"
            ))
        })
    }
}

#[cfg(test)]
mod tests;
