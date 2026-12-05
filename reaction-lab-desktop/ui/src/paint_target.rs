use crate::paint::Paint;
use crate::rgba::Rgba;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PaintTarget {
    pub(crate) background: Rgba,
    pub(crate) border_color: Rgba,
    pub(crate) color: Rgba,
    pub(crate) opacity: f32,
    pub(crate) offset_left: f32,
    pub(crate) offset_top: f32,
    pub(crate) scale: f32,
}

impl PaintTarget {
    pub(crate) fn of(paint: &Paint, color: Rgba) -> Self {
        Self {
            background: paint.background.unwrap_or(Rgba::TRANSPARENT),
            border_color: paint.border.map_or(Rgba::TRANSPARENT, |border| border.color),
            color,
            opacity: paint.opacity,
            offset_left: paint.offset_left,
            offset_top: paint.offset_top,
            scale: paint.scale,
        }
    }

    pub(crate) fn mixed(self, other: Self, amount: f32) -> Self {
        let blend = |from: f32, to: f32| from + (to - from) * amount;

        Self {
            background: Self::mixed_color(self.background, other.background, amount),
            border_color: Self::mixed_color(self.border_color, other.border_color, amount),
            color: Self::mixed_color(self.color, other.color, amount),
            opacity: blend(self.opacity, other.opacity),
            offset_left: blend(self.offset_left, other.offset_left),
            offset_top: blend(self.offset_top, other.offset_top),
            scale: blend(self.scale, other.scale),
        }
    }

    fn mixed_color(from: Rgba, to: Rgba, amount: f32) -> Rgba {
        let alpha = from.alpha + (to.alpha - from.alpha) * amount;

        if alpha <= 0.0 {
            return Rgba::TRANSPARENT;
        }

        let channel =
            |first: f32, second: f32| (first * from.alpha + (second * to.alpha - first * from.alpha) * amount) / alpha;

        Rgba {
            red: channel(from.red, to.red),
            green: channel(from.green, to.green),
            blue: channel(from.blue, to.blue),
            alpha,
        }
    }
}
