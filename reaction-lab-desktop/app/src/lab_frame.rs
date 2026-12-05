use reaction_lab_ui::UiRect;

use crate::builder_overlay::BuilderOverlay;
use crate::hud_placement::HudPlacement;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LabFrame {
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) hud: Option<HudPlacement>,
    pub(crate) language_rect: Option<UiRect>,
    pub(crate) theme_rect: Option<UiRect>,
    pub(crate) reaction_select_rect: Option<UiRect>,
    pub(crate) energy_plot_rect: Option<UiRect>,
    pub(crate) builder_overlay: Option<BuilderOverlay>,
}
