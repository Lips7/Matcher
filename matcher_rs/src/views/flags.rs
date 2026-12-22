/// Ordered text transformations. Combine flags with `|` and validate external masks with `checked`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Transform(pub(crate) u16);

// Declaration order defines execution. Explicit bit numbers are the wire format.
// An optional mapping after => replaces the ordinary one when EMOJI is enabled.
macro_rules! transform_stages {
    ($define:ident) => {
        $define! {
            DELETE = 1 => DELETE_KEEP_EMOJI,
            NORMALIZE = 2 => NORMALIZE_KEEP_EMOJI,
            VARIANT = 0,
            DIGIT = 5,
            ROMANIZE = 6 => ROMANIZE_WITH_EMOJI,
            ROMANIZE_COMPACT = 7,
            EMOJI = 8,
            DIACRITIC = 3,
            CONFUSABLE = 4,
        }
    };
}

macro_rules! define_flags {
    ($($flag:ident = $bit:literal $(=> $emoji:ident)?,)*) => {
        impl Transform {
            pub const NONE: Self = Self(0);
            $(pub const $flag: Self = Self(1 << $bit);)*
            /// Named flags in pipeline order, including the identity.
            pub const FLAGS: &'static [(&'static str, Self)] = &[
                ("NONE", Self::NONE), $((stringify!($flag), Self::$flag),)*
            ];
            pub(crate) const MASK: u16 = 0 $(| Self::$flag.0)*;
        }
    };
}
transform_stages!(define_flags);

impl Transform {
    pub const fn bits(self) -> u16 {
        self.0
    }
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    /// Tests whether all requested bits are set. Every mask contains NONE.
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
