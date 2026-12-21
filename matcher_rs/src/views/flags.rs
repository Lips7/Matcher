use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Transform: u16 {
        const NONE = 0b00000001;
        const VARIANT_NORM = 0b00000010;
        const DELETE = 0b00000100;
        const NORMALIZE = 0b00001000;
        const DELETE_NORMALIZE = Self::DELETE.bits() | Self::NORMALIZE.bits();
        const VARIANT_NORM_DELETE_NORMALIZE = Self::VARIANT_NORM.bits() | Self::DELETE_NORMALIZE.bits();
        const ROMANIZE = 0b00010000;
        const ROMANIZE_CHAR = 0b00100000;
        const EMOJI_NORM = 0b01000000;
        const DIACRITIC = 1 << 7;
        const CONFUSABLE = 1 << 8;
        const NUMBER = 1 << 9;
    }
}
