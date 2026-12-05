use cosmic_text::CacheKey;

use crate::icon_name::IconName;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MaskKey {
    Icon(IconName, u32),
    Glyph(CacheKey),
}
