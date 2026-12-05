use reaction_lab_ui::UiRect;

use crate::hud_placement::HudPlacement;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LabFrame {
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) hud: Option<HudPlacement>,
    pub(crate) language_rect: Option<UiRect>,
    pub(crate) theme_rect: Option<UiRect>,
}
