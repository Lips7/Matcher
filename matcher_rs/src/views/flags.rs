/// Selects the text transformations for one rule.
///
/// Pass a mask to [`MatcherBuilder::add_literal`](crate::MatcherBuilder::add_literal)
/// or [`MatcherBuilder::add_expression`](crate::MatcherBuilder::add_expression).
/// The matcher parses expression syntax first, then transforms each literal
/// and the input with the same settings. [`DELETE`](Self::DELETE) additionally
/// searches a version of the input with selected characters removed.
/// [`Match`](crate::Match) offsets always refer to the original UTF-8 input.
///
/// # Layout
///
/// Combine flags with `|` or `|=`. The order of the operands has no effect.
/// The table lists the main stages in execution order. The numeric values
/// are the bits used by [`bits`](Self::bits) and [`checked`](Self::checked).
///
/// | Flag | Mask | Example |
/// | --- | ---: | --- |
/// | [`NONE`](Self::NONE) | `0x0000` | Keep the original text |
/// | [`DELETE`](Self::DELETE) | `0x0002` | Also search `a-b` as `ab` |
/// | [`NORMALIZE`](Self::NORMALIZE) | `0x0004` | `Ａß` → `ass` |
/// | [`VARIANT`](Self::VARIANT) | `0x0001` | `國` → `国` |
/// | [`DIGIT`](Self::DIGIT) | `0x0020` | `壹二` → `12` |
/// | [`ROMANIZE`](Self::ROMANIZE) | `0x0040` | `西安` → `xi an` |
/// | [`ROMANIZE_COMPACT`](Self::ROMANIZE_COMPACT) | `0x0080` | `西安` → `xian` |
/// | [`EMOJI`](Self::EMOJI) | `0x0100` | `a🔥b` → `a fire b` |
/// | [`DIACRITIC`](Self::DIACRITIC) | `0x0008` | `café` → `cafe` |
/// | [`CONFUSABLE`](Self::CONFUSABLE) | `0x0010` | Cyrillic `а` → Latin `a` |
///
/// Choose at most one romanization mode. Bitwise operators combine masks
/// without checking them. Use [`checked`](Self::checked) to validate external
/// settings before building a matcher. With the `serde` feature, a standalone
/// `Transform` serializes as a `u16` and both directions validate the mask.
///
/// # Examples
///
/// Match case and accent variations while preserving the source spelling.
///
/// ```rust
/// use matcher_rs::{Matcher, Transform};
///
/// let flags = Transform::NORMALIZE | Transform::DIACRITIC;
/// let matcher = Matcher::builder().add_literal(1, flags, "cafe").build().unwrap();
/// let text = "Un CAFÉ, merci";
/// let hit = matcher.find(text).unwrap();
/// assert_eq!(&text[hit.range()], "CAFÉ");
/// assert_eq!(flags.to_string(), "normalize_diacritic");
/// ```
///
/// Adding a stage can change an existing match. Here the input contains
/// a long s (U+017F). Normalization runs before visual folding, regardless
/// of the order in which the flags were combined.
///
/// ```rust
/// use matcher_rs::{Matcher, Transform};
///
/// let visual = Transform::CONFUSABLE;
/// let matcher = Matcher::builder()
///     .add_literal(1, visual, "f")
///     .add_literal(2, visual | Transform::NORMALIZE, "f")
///     .build()
///     .unwrap();
/// assert_eq!(matcher.match_ids("ſ"), [1]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Transform(pub(crate) u16);

// Internal scalar mask metadata, never a public transform.
pub(crate) const NON_ASCII_FOLD: u16 = 1 << 15;
// Track the input independently. A non-ASCII key can expand into ASCII.
pub(crate) const NON_ASCII_NORMALIZE_KEY: u16 = 1 << 14;
// Non-ASCII keys that can supply a non-ASCII byte or an ASCII
// letter or digit. The other nonempty replacements are separators.
pub(crate) const NON_SEPARATOR_FOLD: u16 = 1 << 13;
// A non-ASCII replacement or a changed word class at either edge.
pub(crate) const NON_ASCII_OR_EDGE_FOLD: u16 = 1 << 12;
const _: () = assert!(
    Transform::MASK
        & (NON_ASCII_FOLD | NON_ASCII_NORMALIZE_KEY | NON_SEPARATOR_FOLD | NON_ASCII_OR_EDGE_FOLD)
        == 0
);

// Declaration order defines execution. Explicit bit numbers are the wire format.
// An optional mapping after => replaces the ordinary one when EMOJI is enabled.
macro_rules! transform_stages {
    ($define:ident) => {
        $define! {
            /// Also searches input with punctuation, symbols, marks, separators,
            /// controls and format characters removed.
            ///
            /// Rule text keeps these characters. Both input views use the other
            /// selected transforms. A rule for `ab` can therefore match `a-b`, while
            /// a rule for `a-b` still requires the hyphen. Counts are evaluated
            /// separately in each view.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::DELETE, "ab")
            ///     .add_literal(2, Transform::DELETE, "a-b")
            ///     .build()
            ///     .unwrap();
            /// assert_eq!(matcher.match_ids("ab"), [1]);
            /// let mut ids = matcher.match_ids("a-b");
            /// ids.sort_unstable();
            /// assert_eq!(ids, [1, 2]);
            /// ```
            DELETE = 1 => DELETE_KEEP_EMOJI,

            /// Applies Unicode NFKC followed by case folding to each scalar.
            ///
            /// Full-width `Ａ` becomes `a` and `ß` expands to `ss`. Adjacent
            /// scalars are processed independently, so a base letter and a
            /// following combining mark cannot compose. Add
            /// [`DIACRITIC`](Self::DIACRITIC) for accent-insensitive Latin text.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::NORMALIZE, "strasse")
            ///     .build()
            ///     .unwrap();
            /// let text = "Die Ｓtraße";
            /// let hit = matcher.find(text).unwrap();
            /// assert_eq!(&text[hit.range()], "Ｓtraße");
            /// ```
            NORMALIZE = 2 => NORMALIZE_KEEP_EMOJI,

            /// Unifies configured CJK character variants, including traditional
            /// Chinese forms such as `國` → `国` and half-width katakana.
            ///
            /// Mappings are character based. With [`NORMALIZE`](Self::NORMALIZE),
            /// compatibility forms are folded first, so `車` and `車` both become `车`.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::VARIANT, "中國")
            ///     .build()
            ///     .unwrap();
            /// assert!(matcher.is_match("中国"));
            /// assert_eq!(matcher.rule(1).unwrap().text, "中國");
            /// ```
            VARIANT = 0,

            /// Maps individual Unicode digits and selected Chinese numeral
            /// characters to ASCII digits. Units such as `十` remain intact.
            ///
            /// Explicit digit mappings take priority over [`NORMALIZE`](Self::NORMALIZE)
            /// and [`VARIANT`](Self::VARIANT) so `⑴` becomes `1` and `參` becomes `3`.
            /// The digit stage also handles digits produced by those folds.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let flags = Transform::NORMALIZE | Transform::VARIANT | Transform::DIGIT;
            /// let matcher = Matcher::builder().add_literal(1, flags, "13").build().unwrap();
            /// assert!(matcher.is_match("⑴參"));
            /// assert!(matcher.is_match("⼀三")); // U+2F00 folds to 一, then to 1.
            /// assert!(!matcher.is_match("十三"));
            /// ```
            DIGIT = 5,

            /// Converts mapped characters to space-separated readings using
            /// Chinese pinyin, Japanese kana romaji and Korean Revised Romanization.
            /// Each character has one reading independent of its context.
            ///
            /// Generated syllables are separated from adjacent text by an ASCII
            /// space. Existing spaces are preserved, and no padding is added at
            /// either end. A generated syllable at a rule edge requires a word
            /// boundary there. A literal ASCII substring keeps its usual semantics.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::ROMANIZE, "西")
            ///     .build()
            ///     .unwrap();
            /// assert!(matcher.is_match("xi an"));
            /// assert!(!matcher.is_match("xian"));
            /// assert!(!matcher.is_match("先"));
            /// ```
            ROMANIZE = 6 => ROMANIZE_WITH_EMOJI,

            /// Uses the readings of [`ROMANIZE`](Self::ROMANIZE) without adding
            /// spaces or syllable guards. Existing spaces remain in the text.
            ///
            /// This permits matches across syllable boundaries. Both `西安` and
            /// `先` become `xian`. Combining the two romanization modes is invalid.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::ROMANIZE_COMPACT, "xian")
            ///     .build()
            ///     .unwrap();
            /// assert!(matcher.is_match("西安"));
            /// assert!(matcher.is_match("先"));
            /// assert!(!matcher.is_match("xi an"));
            /// ```
            ROMANIZE_COMPACT = 7,

            /// Replaces mapped emoji with English names such as `🔥` → `fire`.
            ///
            /// Names use underscores between words and follow the spacing and
            /// rule-edge conventions of [`ROMANIZE`](Self::ROMANIZE). Mapped emoji
            /// survive [`DELETE`](Self::DELETE) and [`NORMALIZE`](Self::NORMALIZE).
            /// Multi-character sequences are processed scalar by scalar. Skin
            /// tones, zero-width joiners and variation selectors 15 and 16 are
            /// discarded before syllable spacing is determined.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::EMOJI, "fire")
            ///     .build()
            ///     .unwrap();
            /// let text = "a🔥b";
            /// let hit = matcher.find(text).unwrap();
            /// assert_eq!(&text[hit.range()], "🔥");
            /// ```
            EMOJI = 8,

            /// Strips decomposable accents from Latin letters and removes
            /// combining marks in U+0300 through U+036F.
            ///
            /// Both `é` and `e\u{301}` become `e`. Case is preserved unless
            /// [`NORMALIZE`](Self::NORMALIZE) is enabled. Combining marks are
            /// removed before inserting token separators, and Latin accents
            /// in generated emoji names are folded afterwards.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::DIACRITIC, "cafe")
            ///     .build()
            ///     .unwrap();
            /// assert!(matcher.is_match("café"));
            /// assert!(matcher.is_match("cafe\u{301}"));
            /// assert!(!matcher.is_match("CAFÉ"));
            /// ```
            DIACRITIC = 3,

            /// Folds selected non-ASCII lookalikes to Latin letters.
            ///
            /// ASCII sources are unchanged. Earlier transforms can change the
            /// result. For example, this flag alone maps `ſ` to `f`, whereas
            /// [`NORMALIZE`](Self::NORMALIZE) first folds it to `s`.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::{Matcher, Transform};
            ///
            /// let matcher = Matcher::builder()
            ///     .add_literal(1, Transform::CONFUSABLE, "cat")
            ///     .build()
            ///     .unwrap();
            /// // U+0430 is Cyrillic small letter a.
            /// assert!(matcher.is_match("c\u{0430}t"));
            /// assert!(!matcher.is_match("cut"));
            /// ```
            CONFUSABLE = 4,
        }
    };
}

macro_rules! define_flags {
    ($($(#[$doc:meta])* $flag:ident = $bit:literal $(=> $emoji:ident)?,)*) => {
        impl Transform {
            /// The default mask, with no transformations. Matching is case sensitive.
            ///
            /// This is the empty set of bits. Combining it with another mask
            /// leaves that mask unchanged. To request both exact and transformed
            /// rules, give each rule its own ID.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::Transform;
            ///
            /// assert_eq!(Transform::default(), Transform::NONE);
            /// assert_eq!(Transform::NONE.bits(), 0);
            /// assert_eq!(Transform::NONE | Transform::DELETE, Transform::DELETE);
            /// ```
            pub const NONE: Self = Self(0);
            $($(#[$doc])* pub const $flag: Self = Self(1 << $bit);)*
            /// All named masks in pipeline order, starting with [`NONE`](Self::NONE).
            ///
            /// Skip the identity when listing the active stages of a mask.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use matcher_rs::Transform;
            ///
            /// let flags = Transform::VARIANT | Transform::NORMALIZE;
            /// let names: Vec<_> = Transform::FLAGS.iter()
            ///     .filter(|&&(_, flag)| flag != Transform::NONE && flags.contains(flag))
            ///     .map(|&(name, _)| name)
            ///     .collect();
            /// assert_eq!(names, ["NORMALIZE", "VARIANT"]);
            /// ```
            pub const FLAGS: &'static [(&'static str, Self)] = &[
                ("NONE", Self::NONE), $((stringify!($flag), Self::$flag),)*
            ];
            pub(crate) const MASK: u16 = 0 $(| Self::$flag.0)*;
        }
    };
}
transform_stages!(define_flags);

impl Transform {
    /// Returns the raw `u16` mask. [`checked`](Self::checked) validates it on input.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::Transform;
    ///
    /// let flags = Transform::DELETE | Transform::NORMALIZE;
    /// assert_eq!(flags.bits(), 6);
    /// assert_eq!(Transform::checked(flags.bits()).unwrap(), flags);
    /// ```
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// Combines both masks like `|`, including in constant expressions.
    /// Use [`checked`](Self::checked) to reject conflicting romanization modes.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::Transform;
    ///
    /// const SEARCH: Transform = Transform::NORMALIZE.union(Transform::DIGIT);
    /// assert_eq!(SEARCH, Transform::NORMALIZE | Transform::DIGIT);
    /// ```
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns whether every bit of `other` is set in this mask.
    ///
    /// Every mask contains [`NONE`](Self::NONE). Test equality with `NONE`
    /// to determine whether a mask selects no transformations.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::Transform;
    ///
    /// let flags = Transform::NORMALIZE | Transform::DIGIT;
    /// assert!(flags.contains(Transform::DIGIT));
    /// assert!(!flags.contains(Transform::DIGIT | Transform::DELETE));
    /// assert!(flags.contains(Transform::NONE));
    /// assert_ne!(flags, Transform::NONE);
    /// ```
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl From<Transform> for u16 {
    fn from(value: Transform) -> Self {
        value.bits()
    }
}

impl std::ops::BitOr for Transform {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl std::ops::BitOrAssign for Transform {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl std::ops::BitAnd for Transform {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}
