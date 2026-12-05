use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::style_helpers::{fr, length};
use reaction_lab_ui::taffy::{AlignItems, AlignSelf, JustifyContent};
use reaction_lab_ui::{CornerRadii, DesignTokens, Element, ElementKey, IconName, Paint, TextAlignment, TextBlock};

use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::chem_equation_view::ChemEquationView;
use crate::conditions_entries::ConditionsEntries;
use crate::conditions_format::ConditionsFormat;
use crate::control_size::ControlSize;
use crate::equilibrium_lean::EquilibriumLean;
use crate::equilibrium_panel_view::EquilibriumPanelView;
use crate::lab::Lab;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::rate_panel_view::RatePanelView;
use crate::reaction_summary::ReactionSummary;
use crate::select_view::SelectView;
use crate::shell_style::ShellStyle;
use crate::slider_setting::SliderSetting;
use crate::slider_view::SliderView;
use crate::spinner_view::SpinnerView;
use crate::standard_state::StandardState;

pub(crate) struct ConditionsSheetView;

impl ConditionsSheetView {
    const LABEL_COLUMN: f32 = 88.0;
    const VALUE_COLUMN: f32 = 80.0;
    const HOTTEST_CELSIUS: f64 = 1500.0;
    const CELSIUS_STEP: f64 = 5.0;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("conditions")
    }

    pub(crate) fn select_key() -> ElementKey {
        Self::key().child("reaction")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let key = Self::key();
        let header = Element::container()
            .row()
            .align_items(AlignItems::FLEX_START)
            .justify(JustifyContent::SPACE_BETWEEN)
            .gap(DesignTokens::SPACE_3)
            .child(Element::text(
                TextBlock::plain(
                    lab.text("lab.conditions.title"),
                    style.sans(DesignTokens::TEXT_XL, 1.25).weight(500).color(colors.text_primary),
                )
                .single_line(),
            ))
            .child(
                Buttons::icon(
                    style,
                    key.child("close"),
                    ControlSize::Small,
                    IconName::X,
                    &lab.text("lab.conditions.close"),
                    LabMessage::CloseConditions,
                )
                .autofocus(),
            );
        let mut body = Element::container().column().gap(DesignTokens::SPACE_5).child(Self::controls(style, lab));

        body = match lab.conditions_reaction() {
            Some(reaction) => {
                body.child(Self::reaction(style, lab, &reaction)).children(Self::analysis(style, lab, &reaction))
            }
            None => body.child(Self::note(style, lab.text("lab.conditions.empty"))),
        };

        let panel = Element::container()
            .key(key)
            .column()
            .width(DesignTokens::SHEET_INLINE_SIZE)
            .max_width_percent(1.0)
            .fill_height()
            .gap(DesignTokens::SPACE_4)
            .padding(DesignTokens::SPACE_5)
            .paint(
                Paint::default()
                    .background(colors.surface_panel)
                    .shadows(&style.elevation(4))
                    .radii(CornerRadii::all(0.0)),
            )
            .color(colors.text_primary)
            .role(Role::Dialog)
            .label(lab.text("lab.conditions.title"))
            .on_dismiss(LabMessage::CloseConditions)
            .child(header)
            .child(
                body.key(key.child("body"))
                    .min_height_zero()
                    .shrink(1.0)
                    .scroll_vertically()
                    .scroll_gutter(ShellStyle::SCROLLBAR_GUTTER),
            );

        Element::container().cover().row().justify(JustifyContent::FLEX_END).pointer_through().child(panel)
    }

    fn controls(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let conditions = lab.conditions;
        let language = lab.language();
        let celsius = conditions.celsius();
        let celsius_text = lab.format("lab.conditions.celsius", &[("value", celsius.into())]);
        let atmospheres_text = lab.format(
            "lab.conditions.atmospheres",
            &[("value", ConditionsFormat::atmospheres(conditions.kilopascals, language).into())],
        );
        let temperature = SliderView::build(
            style,
            Self::key().child("temperature"),
            &lab.text("lab.conditions.temperature"),
            &celsius_text,
            SliderSetting { value: celsius, minimum: 0.0, maximum: Self::HOTTEST_CELSIUS, step: Self::CELSIUS_STEP },
            false,
            LabMessage::SetCelsius,
        );
        let pressure = SliderView::build(
            style,
            Self::key().child("pressure"),
            &lab.text("lab.conditions.pressure"),
            &atmospheres_text,
            SliderSetting {
                value: ConditionsFormat::pressure_stop_of(conditions.kilopascals) as f64,
                minimum: 0.0,
                maximum: (ConditionsFormat::PRESSURE_STOPS_ATMOSPHERES.len() - 1) as f64,
                step: 1.0,
            },
            false,
            LabMessage::SetPressureStop,
        );

        Element::container()
            .column()
            .gap(DesignTokens::SPACE_3)
            .role(Role::Region)
            .label(lab.text("lab.conditions.controls"))
            .child(Self::control(style, &lab.text("lab.conditions.temperature"), temperature, &celsius_text))
            .child(Self::control(style, &lab.text("lab.conditions.pressure"), pressure, &atmospheres_text))
            .child(
                Buttons::text(
                    style,
                    Self::key().child("reset"),
                    ButtonVariant::Ghost,
                    ControlSize::Small,
                    &lab.text("lab.conditions.reset"),
                    None,
                    LabMessage::ResetConditions,
                )
                .align_self(AlignSelf::FLEX_START),
            )
    }

    fn control(style: &ShellStyle, label: &str, slider: Element<LabMessage>, value: &str) -> Element<LabMessage> {
        let colors = &style.colors;

        Element::container()
            .grid(vec![length(Self::LABEL_COLUMN), fr(1.0), length(Self::VALUE_COLUMN)], Vec::new())
            .align_items(AlignItems::CENTER)
            .gap(DesignTokens::SPACE_2)
            .child(Element::text(
                TextBlock::plain(label, style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary))
                    .single_line(),
            ))
            .child(Element::container().row().center_items().gap(DesignTokens::SPACE_3).child(slider))
            .child(
                Element::text(
                    TextBlock::plain(value, style.mono(DesignTokens::TEXT_XS, 1.5).color(colors.text_primary))
                        .aligned(TextAlignment::End)
                        .single_line(),
                )
                .access_hidden(),
            )
    }

    fn reaction(style: &ShellStyle, lab: &Lab, reaction: &ReactionSummary) -> Element<LabMessage> {
        let colors = &style.colors;
        let focused = lab.conditions_focused(reaction);
        let verdict = focused.as_ref().and_then(|focused| {
            lab.analysis.verdict_of(
                &focused.reaction.id,
                LabConditions { kelvin: focused.kelvin, kilopascals: focused.kilopascals },
            )
        });
        let phases = focused
            .as_ref()
            .and_then(|focused| focused.conditions.equilibrium.as_ref().map(|equilibrium| equilibrium.phases.clone()));
        let shown = match &phases {
            Some(phases) => Self::with_phases(reaction, phases),
            None => reaction.clone(),
        };
        let reversible =
            reaction.is_reversible || verdict.is_some_and(|verdict| verdict.lean == Some(EquilibriumLean::Equilibrium));
        let catalog_celsius = reaction.temperature_kelvin.map(LabConditions::celsius_of);
        let mut catalog = Vec::new();

        if let Some(celsius) = catalog_celsius {
            catalog.push(lab.format("lab.conditions.catalogTemperature", &[("celsius", celsius.into())]));
        }

        if let Some(catalyst) = &reaction.catalyst {
            catalog.push(lab.format("lab.conditions.catalogCatalyst", &[("catalyst", catalyst.clone().into())]));
        }

        Element::container()
            .column()
            .align_items(AlignItems::FLEX_START)
            .gap(DesignTokens::SPACE_2)
            .role(Role::Region)
            .label(lab.text("lab.conditions.reaction"))
            .child(SelectView::trigger(
                style,
                Self::select_key(),
                &lab.text("lab.conditions.reaction"),
                &reaction.name,
                &lab.reaction_menu,
                LabMessage::ReactionMenu,
            ))
            .child(ChemEquationView::build(
                style,
                &shown,
                reversible,
                &lab.text("lab.conditions.yields"),
                style.sans(DesignTokens::TEXT_MD, 1.5),
            ))
            .maybe((!catalog.is_empty()).then(|| {
                Element::text(TextBlock::plain(
                    catalog.join(" "),
                    style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary),
                ))
            }))
            .maybe(catalog_celsius.map(|_| {
                Buttons::text(
                    style,
                    Self::key().child("use-catalog"),
                    ButtonVariant::Secondary,
                    ControlSize::Small,
                    &lab.text("lab.conditions.useCatalog"),
                    None,
                    LabMessage::UseCatalogConditions,
                )
            }))
    }

    fn analysis(style: &ShellStyle, lab: &Lab, reaction: &ReactionSummary) -> Vec<Element<LabMessage>> {
        let colors = &style.colors;

        if lab.analysis.focus_failed {
            return vec![Self::note(style, lab.text("lab.conditions.failed")).role(Role::Alert)];
        }

        let Some(focused) = lab.conditions_focused(reaction) else {
            return vec![SpinnerView::small(style, &lab.text("lab.conditions.working"))];
        };
        let verdict = lab.analysis.verdict_of(
            &focused.reaction.id,
            LabConditions { kelvin: focused.kelvin, kilopascals: focused.kilopascals },
        );
        let mut sections = Vec::new();

        sections.push(match &focused.conditions.equilibrium {
            Some(equilibrium) => EquilibriumPanelView::build(style, lab, &focused, equilibrium, verdict.as_ref()),
            None if ConditionsEntries::in_water(reaction) => {
                Self::note(style, lab.text("lab.conditions.equilibrium.inWater"))
            }
            None => Self::note(
                style,
                lab.format(
                    "lab.conditions.equilibrium.missingEntropy",
                    &[("formulas", focused.conditions.species_without_entropy.join(", ").into())],
                ),
            ),
        });
        sections.push(match &focused.conditions.kinetics {
            Some(kinetics) => RatePanelView::build(style, lab, &focused, kinetics),
            None => Self::note(style, lab.text("lab.conditions.rate.noBarrier")),
        });
        sections.push(Element::text(TextBlock::plain(
            lab.text("lab.conditions.footnote"),
            style.sans(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary),
        )));

        sections
    }

    fn note(style: &ShellStyle, text: String) -> Element<LabMessage> {
        Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_XS, 1.5).color(style.colors.text_secondary)))
    }

    fn with_phases(reaction: &ReactionSummary, phases: &[StandardState]) -> ReactionSummary {
        let mut shown = reaction.clone();

        for (participant, phase) in shown.participants.iter_mut().zip(phases) {
            participant.state = Some(phase.matter_state());
        }

        shown
    }
}
