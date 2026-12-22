use bitflags::bitflags;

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
        bitflags! {
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct Transform: u16 {
                const NONE = 0;
                $(const $flag = 1 << $bit;)*
            }
        }
    };
}
transform_stages!(define_flags);
