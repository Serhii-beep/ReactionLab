use reaction_lab_ui::taffy::{AlignItems, AlignSelf, JustifyContent};
use reaction_lab_ui::{DesignTokens, Element, ElementKey, IconName, TextBlock, UiRect};

use crate::buttons::Buttons;
use crate::chem_equation_view::ChemEquationView;
use crate::conditions_format::ConditionsFormat;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::energy_diagram_view::EnergyDiagramView;
use crate::energy_profile::EnergyProfile;
use crate::energy_tone::EnergyTone;
use crate::energy_verdict::EnergyVerdict;
use crate::equation_term::EquationTerm;
use crate::lab::Lab;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::participant_role::ParticipantRole;
use crate::run_scrubber_view::RunScrubberView;
use crate::run_status::RunStatus;
use crate::run_steps_view::RunStepsView;
use crate::shell_style::ShellStyle;
use crate::spinner_view::SpinnerView;
use crate::water_calorimetry::WaterCalorimetry;
use crate::water_thermometer_view::WaterThermometerView;

pub(crate) struct RunTransportView;

impl RunTransportView {
    const MIN_WIDTH: f32 = 576.0;
    const DIAGRAM_WIDTH: f32 = 744.0;
    const UNTIL_DESKTOP_DIAGRAM_WIDTH: f32 = 864.0;
    const THUMB: f32 = 14.0;
    const UNTIL_DESKTOP_THUMB: f32 = 20.0;
    const DIAGRAM_HEADER_HEIGHT: f32 = 18.0;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("run-transport")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, plot: Option<UiRect>) -> Element<LabMessage> {
        let colors = &style.colors;
        let run = &lab.run;
        let key = Self::key();
        let diagram_open = lab.energy_diagram_open();
        let until_desktop = style.until_desktop;
        let thumb = if until_desktop { Self::UNTIL_DESKTOP_THUMB } else { Self::THUMB };
        let reaction = run.reaction.clone();
        let profile = reaction.as_ref().and_then(|reaction| EnergyProfile::of(reaction, &run.timeline));
        let calorimetry = reaction.as_ref().zip(profile).and_then(|(reaction, profile)| {
            WaterCalorimetry::of(
                reaction,
                profile,
                run.conditions.kelvin - LabConditions::KELVIN_AT_ZERO_CELSIUS,
                LabConditions::water_boiling_kelvin_at(run.conditions.kilopascals)
                    - LabConditions::KELVIN_AT_ZERO_CELSIUS,
            )
        });
        let playback = match run.status {
            RunStatus::Preparing => vec![SpinnerView::small(style, &lab.text("lab.run.preparing"))],
            RunStatus::Finished => vec![Buttons::icon(
                style,
                key.child("replay"),
                ControlSize::Small,
                IconName::RotateCcw,
                &lab.text("lab.run.replay"),
                LabMessage::ReplayRun,
            )],
            _ => {
                let playing = run.status == RunStatus::Playing;

                vec![
                    Buttons::icon(
                        style,
                        key.child("play"),
                        ControlSize::Small,
                        if playing { IconName::Pause } else { IconName::Play },
                        &lab.text(if playing { "lab.run.pause" } else { "lab.run.play" }),
                        LabMessage::TogglePause,
                    ),
                    Buttons::icon(
                        style,
                        key.child("restart"),
                        ControlSize::Small,
                        IconName::RotateCcw,
                        &lab.text("lab.run.restart"),
                        LabMessage::RestartRun,
                    ),
                ]
            }
        };
        let playback = Element::container()
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_1)
            .min_width(if diagram_open {
                2.0 * style.control_height(ControlSize::Small) + DesignTokens::SPACE_1
            } else {
                0.0
            })
            .children(playback);
        let toggle = Buttons::toggle_icon(
            style,
            key.child("diagram"),
            IconName::ChartSpline,
            &lab.text("lab.run.diagram.toggle"),
            diagram_open,
            LabMessage::ToggleEnergyDiagram,
        );
        let controls = if diagram_open {
            Element::container()
                .column()
                .align_items(AlignItems::FLEX_START)
                .justify(JustifyContent::SPACE_BETWEEN)
                .gap(DesignTokens::SPACE_1)
        } else {
            Element::container().row().center_items().gap(DesignTokens::SPACE_1)
        }
        .child(toggle)
        .child(playback);
        let products = Self::terms(lab, ParticipantRole::Product);
        let mut body = Element::container()
            .column()
            .grow(1.0)
            .gap(DesignTokens::SPACE_1_5)
            .min_width_zero()
            .padding_axes(0.0, DesignTokens::SPACE_1);

        if diagram_open {
            if let Some(reaction) = &reaction {
                body = body.child(Self::diagram_header(
                    style,
                    lab,
                    &EnergyVerdict::of(reaction),
                    profile,
                    calorimetry.as_ref(),
                ));
            }

            body = body.child(EnergyDiagramView::build(style, lab, profile, plot, thumb));
        }

        body = body.child(Self::line(style, lab, reaction.as_ref()));
        body = body.child(if run.stepped {
            RunStepsView::build(style, lab)
        } else {
            RunScrubberView::build(style, lab, thumb)
        });

        if run.status == RunStatus::Finished
            && let Some(reaction) = &reaction
        {
            body = body.child(Self::result(style, lab, reaction, &products));
        }

        let end = Element::container()
            .column()
            .center_items()
            .justify(if diagram_open { JustifyContent::SPACE_BETWEEN } else { JustifyContent::FLEX_END })
            .gap(DesignTokens::SPACE_2)
            .maybe(calorimetry.filter(|_| diagram_open).map(|water| {
                WaterThermometerView::build(style, lab, &water).margin_sides(
                    Self::DIAGRAM_HEADER_HEIGHT + DesignTokens::SPACE_1_5,
                    0.0,
                    0.0,
                    0.0,
                )
            }))
            .child(Buttons::icon(
                style,
                key.child("stop"),
                ControlSize::Small,
                if run.status == RunStatus::Finished { IconName::Check } else { IconName::Square },
                &lab.text(if run.status == RunStatus::Finished { "lab.run.done" } else { "lab.run.stop" }),
                LabMessage::StopRun,
            ));
        let host = Element::container()
            .key(key)
            .row()
            .align_items(if diagram_open { AlignItems::STRETCH } else { AlignItems::CENTER })
            .gap(DesignTokens::SPACE_3)
            .min_width(Self::MIN_WIDTH)
            .max_width_percent(1.0)
            .color(colors.text_primary);
        let host = if diagram_open {
            host.width(if until_desktop { Self::UNTIL_DESKTOP_DIAGRAM_WIDTH } else { Self::DIAGRAM_WIDTH })
        } else {
            host
        };

        host.child(controls).child(Self::separator(style)).child(body).child(Self::separator(style)).child(end)
    }

    fn diagram_header(
        style: &ShellStyle,
        lab: &Lab,
        verdict: &EnergyVerdict,
        profile: Option<EnergyProfile>,
        calorimetry: Option<&WaterCalorimetry>,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let tone = match verdict.tone {
            EnergyTone::Exothermic => colors.energy_exo,
            EnergyTone::Endothermic => colors.energy_endo,
            EnergyTone::Unmeasured => colors.text_tertiary,
        };
        let note = match calorimetry {
            Some(water) => Some(lab.format(
                "lab.run.diagram.waterAmount",
                &[
                    ("amount", DecimalFormat::format(water.reaction_moles, 3, 3, language).into()),
                    ("volume", DecimalFormat::format(water.water_milliliters, 0, 0, language).into()),
                ],
            )),
            None if verdict.heat_driven && profile.is_some() => Some(lab.text("lab.run.diagram.asWritten")),
            None => None,
        };

        Element::container()
            .row()
            .align_items(AlignItems::BASELINE)
            .gap(DesignTokens::SPACE_2)
            .height(Self::DIAGRAM_HEADER_HEIGHT)
            .child(Element::text(
                TextBlock::plain(
                    lab.text("lab.run.diagram.title"),
                    style.sans(DesignTokens::TEXT_SM, 1.25).weight(600).color(colors.text_primary),
                )
                .single_line(),
            ))
            .child(Element::text(
                TextBlock::plain(
                    lab.format(
                        &format!("lab.run.diagram.{}", verdict.message_key),
                        &[(
                            "value",
                            DecimalFormat::format(verdict.kilojoules_per_mole.unwrap_or(0.0), 0, 1, language).into(),
                        )],
                    ),
                    style.sans(DesignTokens::TEXT_XS, 1.25).weight(500).color(tone),
                )
                .single_line(),
            ))
            .maybe(note.map(|note| {
                Element::text(
                    TextBlock::plain(note, style.mono(DesignTokens::TEXT_2XS, 1.25).color(colors.text_tertiary))
                        .single_line()
                        .ellipsized(),
                )
                .min_width_zero()
                .shrink(1.0)
                .margin_left_auto()
            }))
    }

    fn line(
        style: &ShellStyle,
        lab: &Lab,
        reaction: Option<&crate::reaction_summary::ReactionSummary>,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let run = &lab.run;
        let language = lab.language();
        let small = style.mono(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary);
        let duration = DecimalFormat::format(run.timeline.duration_seconds, 1, 1, language);
        let clock = if run.status == RunStatus::Finished {
            lab.format("lab.run.finished", &[("duration", duration.into())])
        } else if run.stepped {
            lab.format(
                "lab.run.steppedClock",
                &[("step", lab.text(&format!("lab.run.steps.{}", run.step.key())).into())],
            )
        } else {
            lab.format(
                "lab.run.clock",
                &[
                    ("phase", lab.text(&format!("lab.run.phases.{}", run.current_phase().name.key())).into()),
                    ("elapsed", DecimalFormat::format(run.elapsed_seconds, 1, 1, language).into()),
                    ("duration", duration.into()),
                ],
            )
        };
        let conditions = (!run.conditions.is_standard()).then(|| {
            lab.format(
                "lab.run.conditions",
                &[
                    ("celsius", run.conditions.celsius().into()),
                    ("atmospheres", ConditionsFormat::atmospheres(run.conditions.kilopascals, language).into()),
                ],
            )
        });

        Element::container()
            .row()
            .align_items(AlignItems::BASELINE)
            .justify(JustifyContent::SPACE_BETWEEN)
            .gap(DesignTokens::SPACE_3)
            .maybe(reaction.map(|reaction| {
                ChemEquationView::build(
                    style,
                    reaction,
                    false,
                    &lab.text("lab.run.yields"),
                    style.sans(DesignTokens::TEXT_MD, 1.5),
                )
                .min_width_zero()
                .shrink(1.0)
            }))
            .maybe(
                conditions.map(|text| {
                    Element::text(TextBlock::plain(text, small).single_line()).margin_left_auto().shrink(0.0)
                }),
            )
            .child(Element::text(TextBlock::plain(clock, small.tabular()).single_line()).shrink(0.0))
    }

    fn result(
        style: &ShellStyle,
        lab: &Lab,
        reaction: &crate::reaction_summary::ReactionSummary,
        products: &[EquationTerm],
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let text = style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary);
        let energy = |value: String| {
            Element::container()
                .row()
                .child(
                    Element::text(TextBlock::plain("\u{b7}", text.color(colors.text_tertiary)).single_line())
                        .margin_sides(0.0, DesignTokens::SPACE_2, 0.0, 0.0),
                )
                .child(Element::text(
                    TextBlock::plain(
                        value,
                        style.mono(DesignTokens::TEXT_XS, 1.5).tabular().color(colors.text_secondary),
                    )
                    .single_line(),
                ))
        };

        Element::container()
            .row()
            .wrapping()
            .gap(DesignTokens::SPACE_2)
            .child(
                Element::container()
                    .row()
                    .center_items()
                    .gap(DesignTokens::SPACE_1)
                    .children(ChemEquationView::side(style, products, text))
                    .child(Element::text(TextBlock::plain(lab.text("lab.run.onBench"), text).single_line())),
            )
            .children(
                reaction
                    .enthalpy_kilojoules_per_mole
                    .map(|enthalpy| {
                        [
                            energy(lab.format(
                                "lab.run.enthalpy",
                                &[("value", DecimalFormat::format(enthalpy, 0, 1, language).into())],
                            )),
                            energy(lab.text(if reaction.is_exothermic == Some(true) {
                                "lab.run.exothermic"
                            } else {
                                "lab.run.endothermic"
                            })),
                        ]
                    })
                    .into_iter()
                    .flatten(),
            )
    }

    fn separator(style: &ShellStyle) -> Element<LabMessage> {
        Element::container()
            .width(1.0)
            .shrink(0.0)
            .align_self(AlignSelf::STRETCH)
            .background(style.colors.border_default)
            .access_hidden()
    }

    fn terms(lab: &Lab, role: ParticipantRole) -> Vec<EquationTerm> {
        lab.run.reaction.as_ref().map(|reaction| ChemEquationView::terms(reaction, role)).unwrap_or_default()
    }
}
