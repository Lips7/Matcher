/// Ordered text transformations. Combine flags with `|` and validate external masks with `checked`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Transform(pub(crate) u16);

// Bit positions are execution order.
macro_rules! transform_stages {
    ($define:ident) => {
        $define! {
            VARIANT = 0, DELETE = 1, NORMALIZE = 2, DIACRITIC = 3,
            CONFUSABLE = 4, DIGIT = 5, ROMANIZE = 6, ROMANIZE_COMPACT = 7, EMOJI = 8,
        }
    };
}

macro_rules! define_flags {
    ($($flag:ident = $bit:literal,)*) => {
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
    pub const fn contains(self, other: Self) -> bool {
        if other.0 == 0 {
            self.0 == 0
        } else {
            self.0 & other.0 == other.0
        }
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

impl std::ops::Sub for Transform {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 & !rhs.0)
    }
}
