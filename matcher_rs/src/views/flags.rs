use bitflags::bitflags;

// Keep public iteration in bit order. Each entry maps a stable wire bit to
// its one-based execution position and mapping. Bit zero denotes NONE.
macro_rules! transform_stages {
    ($define:ident) => {
        $define! {
            VARIANT_NORM  = 1 => 1: VARIANT,
            DELETE        = 2 => 2: DELETE,
            NORMALIZE     = 3 => 3: NORMALIZE,
            ROMANIZE      = 4 => 7: ROMANIZE,
            ROMANIZE_CHAR = 5 => 8: ROMANIZE_CHAR,
            EMOJI_NORM    = 6 => 9: EMOJI,
            DIACRITIC     = 7 => 4: DIACRITIC,
            CONFUSABLE    = 8 => 5: CONFUSABLE,
            NUMBER        = 9 => 6: NUMBER,
        }
    };
}

macro_rules! define_flags {
    ($($flag:ident = $bit:literal => $order:literal: $mapping:ident,)*) => {
        bitflags! {
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct Transform: u16 {
                const NONE = 1;
                $(const $flag = 1 << $bit;)*
                const DELETE_NORMALIZE = Self::DELETE.bits() | Self::NORMALIZE.bits();
                const VARIANT_NORM_DELETE_NORMALIZE = Self::VARIANT_NORM.bits() | Self::DELETE_NORMALIZE.bits();
            }
        }
    };
}
transform_stages!(define_flags);
