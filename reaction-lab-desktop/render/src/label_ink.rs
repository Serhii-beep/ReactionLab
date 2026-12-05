use wgpu::Color;

use crate::Look;
use crate::incandescence::Incandescence;
use crate::placed_atom::PlacedAtom;

pub(crate) struct LabelInk {
    pub(crate) dark: Color,
    pub(crate) light: Color,
    pub(crate) ground: Color,
}

impl LabelInk {
    const INK_LUMINANCE: f64 = 0.35;
    const GROUND_LUMINANCE: f64 = 0.5;

    pub(crate) fn for_atom(&self, atom: &PlacedAtom) -> Color {
        let lit_luminance = Self::luminance(atom.color)
            + Incandescence::get().luminance_of(atom.temperature_kelvin, 1.0) / Look::LIT_WHITE_LUMINANCE;

        if lit_luminance > Self::INK_LUMINANCE { self.dark } else { self.light }
    }

    pub(crate) fn ground_halo(&self) -> Color {
        if Self::luminance(self.ground) > Self::GROUND_LUMINANCE { self.dark } else { self.light }
    }

    fn luminance(color: Color) -> f64 {
        0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b
    }
}
