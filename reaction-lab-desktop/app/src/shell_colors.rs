use reaction_lab_render::ThemeColors;
use reaction_lab_ui::Rgba;

use crate::element_category::ElementCategory;
use crate::matter_state::MatterState;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShellColors {
    pub(crate) surface_void: Rgba,
    pub(crate) surface_base: Rgba,
    pub(crate) surface_panel: Rgba,
    pub(crate) surface_raised: Rgba,
    pub(crate) surface_overlay: Rgba,
    pub(crate) surface_hover: Rgba,
    pub(crate) surface_active: Rgba,
    pub(crate) border_subtle: Rgba,
    pub(crate) border_default: Rgba,
    pub(crate) border_strong: Rgba,
    pub(crate) text_primary: Rgba,
    pub(crate) text_secondary: Rgba,
    pub(crate) text_tertiary: Rgba,
    pub(crate) text_disabled: Rgba,
    pub(crate) accent: Rgba,
    pub(crate) accent_hover: Rgba,
    pub(crate) accent_pressed: Rgba,
    pub(crate) accent_subtle: Rgba,
    pub(crate) accent_ring: Rgba,
    pub(crate) accent_contrast: Rgba,
    pub(crate) danger: Rgba,
    pub(crate) warning: Rgba,
    pub(crate) success: Rgba,
    pub(crate) info: Rgba,
    pub(crate) glass_bg: Rgba,
    pub(crate) glass_border: Rgba,
    pub(crate) scrim: Rgba,
    pub(crate) cat_ink: Rgba,
    pub(crate) energy_exo: Rgba,
    pub(crate) energy_endo: Rgba,
    dark: bool,
}

impl ShellColors {
    pub(crate) fn of(dark: bool) -> Self {
        let theme = if dark { ThemeColors::DARK } else { ThemeColors::LIGHT };
        let color = Rgba::from_linear;

        Self {
            surface_void: color(theme.surface_void),
            surface_base: color(theme.surface_base),
            surface_panel: color(theme.surface_panel),
            surface_raised: color(theme.surface_raised),
            surface_overlay: color(theme.surface_overlay),
            surface_hover: color(theme.surface_hover),
            surface_active: color(theme.surface_active),
            border_subtle: color(theme.border_subtle),
            border_default: color(theme.border_default),
            border_strong: color(theme.border_strong),
            text_primary: color(theme.text_primary),
            text_secondary: color(theme.text_secondary),
            text_tertiary: color(theme.text_tertiary),
            text_disabled: color(theme.text_disabled),
            accent: color(theme.accent),
            accent_hover: color(theme.accent_hover),
            accent_pressed: color(theme.accent_pressed),
            accent_subtle: color(theme.accent_subtle),
            accent_ring: color(theme.accent_ring),
            accent_contrast: color(theme.accent_contrast),
            danger: color(theme.danger),
            warning: color(theme.warning),
            success: color(theme.success),
            info: color(theme.info),
            glass_bg: color(theme.glass_bg),
            glass_border: color(theme.glass_border),
            scrim: color(theme.scrim),
            cat_ink: color(theme.cat_ink),
            energy_exo: color(theme.energy_exo),
            energy_endo: color(theme.energy_endo),
            dark,
        }
    }

    pub(crate) fn category(&self, category: ElementCategory) -> Rgba {
        let theme = if self.dark { ThemeColors::DARK } else { ThemeColors::LIGHT };

        Rgba::from_linear(match category {
            ElementCategory::AlkaliMetal => theme.cat_alkali,
            ElementCategory::AlkalineEarthMetal => theme.cat_alkaline_earth,
            ElementCategory::TransitionMetal => theme.cat_transition,
            ElementCategory::PostTransitionMetal => theme.cat_post_transition,
            ElementCategory::Metalloid => theme.cat_metalloid,
            ElementCategory::NonMetal => theme.cat_nonmetal,
            ElementCategory::Halogen => theme.cat_halogen,
            ElementCategory::NobleGas => theme.cat_noble,
            ElementCategory::Lanthanide => theme.cat_lanthanide,
            ElementCategory::Actinide => theme.cat_actinide,
            ElementCategory::Unknown => theme.cat_unknown,
        })
    }

    pub(crate) fn state(&self, state: MatterState) -> Rgba {
        let theme = if self.dark { ThemeColors::DARK } else { ThemeColors::LIGHT };

        Rgba::from_linear(match state {
            MatterState::Solid => theme.state_solid,
            MatterState::Liquid => theme.state_liquid,
            MatterState::Gas => theme.state_gas,
            MatterState::Aqueous => theme.state_aqueous,
            MatterState::Plasma => theme.state_plasma,
        })
    }
}
