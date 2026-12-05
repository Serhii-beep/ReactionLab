use crate::ui_rect::UiRect;

pub(crate) struct ScrollbarGeometry;

impl ScrollbarGeometry {
    pub(crate) const WIDTH: f32 = 6.0;
    pub(crate) const INSET: f32 = 2.0;
    const SHORTEST_THUMB: f32 = 24.0;

    pub(crate) fn thumb(container: UiRect, scale: f32, extent: f32, offset: f32) -> UiRect {
        let viewport_height = container.height / scale;
        let thumb_height = Self::thumb_height(viewport_height, extent);
        let thumb_top = (viewport_height - thumb_height) * offset / extent;

        UiRect::new(
            container.right() - (Self::WIDTH + Self::INSET) * scale,
            container.top + (thumb_top + Self::INSET) * scale,
            Self::WIDTH * scale,
            (thumb_height - 2.0 * Self::INSET) * scale,
        )
    }

    pub(crate) fn offset_per_pixel(container: UiRect, scale: f32, extent: f32) -> f32 {
        let viewport_height = container.height / scale;
        let track = (viewport_height - Self::thumb_height(viewport_height, extent)).max(1.0);

        extent / (track * scale)
    }

    fn thumb_height(viewport_height: f32, extent: f32) -> f32 {
        (viewport_height * viewport_height / (viewport_height + extent)).max(Self::SHORTEST_THUMB)
    }
}
