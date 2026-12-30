use std::fmt;

#[macro_use]
mod flags;
pub use flags::Transform;

impl Transform {
    pub(crate) fn intersects(self, flags: Self) -> bool {
        self.bits() & flags.bits() != 0
    }
    pub(crate) fn is_empty(self) -> bool {
        self == Self::NONE
    }

    /// Validates a raw mask from a rule table or configuration file.
    ///
    /// Zero selects [`NONE`](Self::NONE). Use [`bits`](Self::bits) for the
    /// reverse conversion.
    ///
    /// # Errors
    ///
    /// Returns [`MatcherError::InvalidTransform`](crate::MatcherError::InvalidTransform)
    /// if any bit is unknown or both [`ROMANIZE`](Self::ROMANIZE) and
    /// [`ROMANIZE_COMPACT`](Self::ROMANIZE_COMPACT) are set.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{MatcherError, Transform};
    ///
    /// assert_eq!(Transform::checked(0).unwrap(), Transform::NONE);
    /// assert_eq!(Transform::checked(6).unwrap(), Transform::DELETE | Transform::NORMALIZE);
    /// let modes = Transform::ROMANIZE | Transform::ROMANIZE_COMPACT;
    /// assert!(Transform::checked(modes.bits()).is_err());
    /// assert!(matches!(
    ///     Transform::checked(0x8000),
    ///     Err(MatcherError::InvalidTransform { bits: 0x8000 }),
    /// ));
    /// ```
    pub fn checked(bits: u16) -> Result<Self, crate::MatcherError> {
        (bits & !Self::MASK == 0)
            .then_some(Self(bits))
            .filter(|t| !t.contains(Self::ROMANIZE | Self::ROMANIZE_COMPACT))
            .ok_or(crate::MatcherError::InvalidTransform { bits })
    }

    pub(crate) const fn without(self, flags: Self) -> Self {
        Self(self.bits() & !flags.bits())
    }

    pub(crate) fn literal_pipeline(self) -> Self {
        self.without(Self::DELETE)
    }
}

mod ascii;
mod mapping;
pub(crate) use flags::{NON_ASCII_FOLD, NON_ASCII_OR_EDGE_FOLD, NON_SEPARATOR_FOLD};
pub(crate) use mapping::shift::Shift;
pub(crate) use mapping::{
    ASCII_STAGES, NORMALIZE_NONEMPTY, RomanizedToken, RomanizedTokens,
    VARIANT_PRESERVES_ASCII_RUNS, delete_covers, deleted_marks, emoji_deletion, emoji_inert,
    romanization_preserves,
};
pub(crate) use mapping::{
    is_normalization_key, may_change, normalization_keys, required::Required,
};
mod pipeline;
mod prefix;
mod projection;

pub(crate) use ascii::ascii_uppercase;

// ASCII input must only be lowercased, and Unicode replacements must never
// introduce uppercase ASCII when the folded index searches a normalized view.
pub(crate) const NORMALIZE_ASCII_FOLD_SAFE: bool =
    mapping::NORMALIZE_ASCII_LOWERCASE_ONLY && mapping::NORMALIZE_NO_ASCII_UPPERCASE_OUTPUT;

// Folded automatons already handle ASCII case. Test input keys here:
// a non-ASCII key can expand into nothing but ASCII (e.g. ß to ss).
#[inline]
pub(crate) fn only_ascii_case_changes(text: &str) -> bool {
    folded_parts(text).is_none()
}

// Everything before the first non-ASCII key needs at most ASCII lowercase.
#[inline]
pub(crate) fn folded_parts(text: &str) -> Option<(&str, &str)> {
    if text.is_ascii() {
        return None;
    }
    let suffix = mapping::changed_suffix(text, flags::NON_ASCII_NORMALIZE_KEY)?;
    Some((&text[..text.len() - suffix.len()], suffix))
}

pub(crate) use prefix::{SharedPrefixes, SharedViews};
pub(crate) use projection::{Projected, ProjectionBuffer};

pub(crate) const CACHE_BYTES: usize = 32 * 1024;

#[derive(Default)]
pub(crate) struct TextBuffer {
    primary: String,
    spare: String,
}

impl TextBuffer {
    // ID queries do not need the source map built by Projected::folded.
    pub(crate) fn folded(&mut self, prefix: &str, suffix: &str) -> String {
        let mut output = self.take(prefix.len() + suffix.len() + 7);
        output.push_str(prefix);
        let mut cursor = 0;
        for (start, end, value) in mapping::folded_edits(suffix) {
            output.push_str(&suffix[cursor..start]);
            value.append(&mut output);
            cursor = end;
        }
        output.push_str(&suffix[cursor..]);
        output.make_ascii_lowercase();
        output
    }

    pub(crate) fn take(&mut self, capacity: usize) -> String {
        if capacity > CACHE_BYTES {
            return String::with_capacity(capacity);
        }
        let mut text = std::mem::take(if self.primary.capacity() != 0 {
            &mut self.primary
        } else {
            &mut self.spare
        });
        text.reserve(capacity);
        text
    }

    fn lowercase(&mut self, input: &str) -> String {
        if input.len() > CACHE_BYTES || (self.primary.capacity() == 0 && self.spare.capacity() == 0)
        {
            return input.to_ascii_lowercase();
        }
        let mut output = self.take(input.len());
        output.push_str(input);
        output.make_ascii_lowercase();
        output
    }

    #[inline(always)]
    pub(crate) fn recycle(&mut self, text: std::borrow::Cow<'_, str>) {
        let dest = if self.primary.capacity() != 0 {
            &mut self.spare
        } else {
            &mut self.primary
        };
        if let std::borrow::Cow::Owned(mut text) = text
            && text.capacity() > dest.capacity()
            && text.capacity() <= CACHE_BYTES
        {
            text.clear();
            *dest = text;
        }
    }
}

impl fmt::Display for Transform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("none");
        }
        for (i, (name, _)) in Self::FLAGS
            .iter()
            .filter(|(_, flag)| !flag.is_empty() && self.contains(*flag))
            .enumerate()
        {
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
        Self::checked(self.bits()).map_err(serde::ser::Error::custom)?;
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
        Self::checked(bits).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
pub(crate) fn normalized_scalar(c: char) -> Option<&'static str> {
    mapping::NORMALIZE.replacement(c)
}

#[cfg(test)]
#[path = "../../tests/unit/views.rs"]
mod tests;
