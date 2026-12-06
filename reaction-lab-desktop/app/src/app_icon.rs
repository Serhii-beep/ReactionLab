use std::sync::OnceLock;

use reaction_lab_ui::{Drawing, DrawingBitmap};
use winit::window::{Icon, WindowAttributes};

pub(crate) struct AppIcon;

impl AppIcon {
    const SIDE: u32 = 128;
    const STRAIGHT_RGBA: &[u8] = include_bytes!("../assets/app-icon.rgba");
    #[cfg(target_os = "windows")]
    const RESOURCE_ID: u16 = 1;

    #[cfg(target_os = "windows")]
    pub(crate) fn decorate(attributes: WindowAttributes) -> WindowAttributes {
        use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};

        let icon = || Icon::from_resource(Self::RESOURCE_ID, None).ok();

        attributes.with_window_icon(icon()).with_taskbar_icon(icon())
    }

    #[cfg(not(target_os = "windows"))]
    pub(crate) fn decorate(attributes: WindowAttributes) -> WindowAttributes {
        attributes.with_window_icon(Icon::from_rgba(Self::STRAIGHT_RGBA.to_vec(), Self::SIDE, Self::SIDE).ok())
    }

    pub(crate) fn drawing(side: f32) -> Option<Drawing> {
        static BITMAP: OnceLock<Option<DrawingBitmap>> = OnceLock::new();

        BITMAP
            .get_or_init(|| DrawingBitmap::from_straight_rgba(Self::SIDE, Self::SIDE, Self::STRAIGHT_RGBA))
            .clone()
            .map(|bitmap| Drawing::bitmap(side, side, bitmap))
    }
}
