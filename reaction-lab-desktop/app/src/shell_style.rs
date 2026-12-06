use reaction_lab_ui::{BoxShadow, DesignTokens, Paint, Rgba, TextStyle, Transition};

use crate::control_size::ControlSize;
use crate::shell_colors::ShellColors;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShellStyle {
    pub(crate) colors: ShellColors,
    pub(crate) dark: bool,
    pub(crate) until_desktop: bool,
    pub(crate) until_wide: bool,
}

impl ShellStyle {
    pub(crate) const WIDE_WIDTH: f32 = 1600.0;
    pub(crate) const DESKTOP_WIDTH: f32 = 1280.0;
    pub(crate) const COMPACT_WIDTH: f32 = 768.0;
    pub(crate) const SCROLLBAR_GUTTER: f32 = 11.0;

    pub(crate) fn new(dark: bool, width: f32) -> Self {
        Self {
            colors: ShellColors::of(dark),
            dark,
            until_desktop: width < Self::DESKTOP_WIDTH,
            until_wide: width < Self::WIDE_WIDTH,
        }
    }

    pub(crate) fn bar_height(&self) -> f32 {
        if self.until_desktop { DesignTokens::UNTIL_DESKTOP_BAR_HEIGHT } else { DesignTokens::BAR_HEIGHT }
    }

    pub(crate) fn control_height(&self, size: ControlSize) -> f32 {
        match (size, self.until_desktop) {
            (ControlSize::Small, false) => DesignTokens::CONTROL_HEIGHT_SM,
            (ControlSize::Medium, false) => DesignTokens::CONTROL_HEIGHT_MD,
            (ControlSize::Large, false) => DesignTokens::CONTROL_HEIGHT_LG,
            (ControlSize::Small, true) => DesignTokens::UNTIL_DESKTOP_CONTROL_HEIGHT_SM,
            (ControlSize::Medium, true) => DesignTokens::UNTIL_DESKTOP_CONTROL_HEIGHT_MD,
            (ControlSize::Large, true) => DesignTokens::UNTIL_DESKTOP_CONTROL_HEIGHT_LG,
        }
    }

    pub(crate) fn elevation(&self, level: usize) -> Vec<BoxShadow> {
        let layers = match (self.dark, level) {
            (false, 1) => DesignTokens::ELEVATION_1,
            (false, 2) => DesignTokens::ELEVATION_2,
            (false, 3) => DesignTokens::ELEVATION_3,
            (false, _) => DesignTokens::ELEVATION_4,
            (true, 1) => DesignTokens::DARK_ELEVATION_1,
            (true, 2) => DesignTokens::DARK_ELEVATION_2,
            (true, 3) => DesignTokens::DARK_ELEVATION_3,
            (true, _) => DesignTokens::DARK_ELEVATION_4,
        };

        layers
            .iter()
            .map(|[_, offset_top, blur, alpha]| BoxShadow::new(*offset_top, *blur, 0.0, Rgba::BLACK.with_alpha(*alpha)))
            .collect()
    }

    pub(crate) fn focus_ring(&self) -> Paint {
        Paint::default()
            .shadows(&[BoxShadow::ring(2.0, self.colors.surface_base), BoxShadow::ring(4.0, self.colors.accent_ring)])
    }

    pub(crate) fn sans(&self, size: f32, leading: f32) -> TextStyle {
        TextStyle::new(size, (size * leading).round())
    }

    pub(crate) fn mono(&self, size: f32, leading: f32) -> TextStyle {
        TextStyle::new(size, (size * leading).round()).mono()
    }

    pub(crate) fn quick(&self) -> Transition {
        Transition::new(DesignTokens::DURATION_FAST, DesignTokens::EASE_STANDARD)
    }
}
