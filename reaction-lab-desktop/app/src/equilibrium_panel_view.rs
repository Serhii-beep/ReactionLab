use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::AlignItems;
use reaction_lab_ui::taffy::style_helpers::{auto, fr, length};
use reaction_lab_ui::{
    DesignTokens, Drawing, DrawingShape, Element, ElementKey, LiveRegion, PathStep, ShapeStroke, TextBlock,
};

use crate::border_dash::BorderDash;
use crate::buttons::Buttons;
use crate::chart_emphasis::ChartEmphasis;
use crate::chart_series::ChartSeries;
use crate::chart_tick::ChartTick;
use crate::chem_formula_view::ChemFormulaView;
use crate::conditions_format::ConditionsFormat;
use crate::conditions_verdict::ConditionsVerdict;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::equilibrium_lean::EquilibriumLean;
use crate::focused_conditions::FocusedConditions;
use crate::lab::Lab;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::participant_role::ParticipantRole;
use crate::pressure_hint::PressureHint;
use crate::reaction_equilibrium::ReactionEquilibrium;
use crate::shell_style::ShellStyle;
use crate::species_amount::SpeciesAmount;
use crate::standard_state::StandardState;
use crate::temperature_chart::TemperatureChart;
use crate::temperature_chart_view::TemperatureChartView;
use reaction_lab_render::ActivationSource;

pub(crate) struct EquilibriumPanelView;

impl EquilibriumPanelView {
    const PERCENT_TICKS: [f64; 3] = [0.0, 50.0, 100.0];
    const LEGEND_LINE: f32 = 16.0;
    const LEGEND_STROKE: f32 = 2.0;
    const BAR_HEIGHT: f32 = 8.0;
    const NOW_OVERHANG: f32 = 3.0;
    const NOW_WIDTH: f32 = 2.0;
    const FORMULA_COLUMN: f32 = 72.0;
    const SMALLEST_AMOUNT: f64 = 1e-9;

    pub(crate) fn build(
        style: &ShellStyle,
        lab: &Lab,
        focused: &FocusedConditions,
        equilibrium: &ReactionEquilibrium,
        verdict: Option<&ConditionsVerdict>,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let key = ElementKey::named("equilibrium");
        let small = style.sans(DesignTokens::TEXT_XS, 1.5);
        let lean_key = match verdict {
            Some(verdict) if verdict.driven_uphill_by.is_some() => Some("driven"),
            Some(verdict) => verdict.lean.map(|lean| match lean {
                EquilibriumLean::Complete => "complete",
                EquilibriumLean::Equilibrium => "equilibrium",
                EquilibriumLean::Reactants => "reactants",
            }),
            None => None,
        };
        let lean_text = match lean_key {
            Some("driven") => {
                let source = match verdict.and_then(|verdict| verdict.driven_uphill_by) {
                    Some(ActivationSource::Light) => "light",
                    _ => "current",
                };

                lab.text(&format!("lab.conditions.equilibrium.lean.driven.{source}"))
            }
            Some("equilibrium") => lab.format(
                "lab.conditions.equilibrium.lean.equilibrium",
                &[(
                    "percent",
                    DecimalFormat::format(
                        verdict.and_then(|verdict| verdict.conversion).unwrap_or(0.0) * 100.0,
                        0,
                        0,
                        language,
                    )
                    .into(),
                )],
            ),
            Some(lean) => lab.text(&format!("lab.conditions.equilibrium.lean.{lean}")),
            None => String::new(),
        };
        let pressure = |kilopascals: f64| ConditionsFormat::atmospheres(kilopascals, language);
        let current_pressure = pressure(focused.kilopascals);
        let numbers = Element::container()
            .column()
            .child(Element::text(TextBlock::plain(
                lab.format(
                    "lab.conditions.equilibrium.gibbs",
                    &[
                        ("value", DecimalFormat::format(equilibrium.gibbs_kilojoules_per_mole, 1, 1, language).into()),
                        (
                            "constant",
                            ConditionsFormat::power_of_ten(equilibrium.log10_equilibrium_constant, language).into(),
                        ),
                    ],
                ),
                small.color(colors.text_secondary),
            )))
            .maybe(equilibrium.crossover_kelvin.map(|kelvin| {
                Element::text(TextBlock::plain(
                    lab.format(
                        "lab.conditions.equilibrium.crossover",
                        &[("celsius", DecimalFormat::format(LabConditions::celsius_of(kelvin), 0, 0, language).into())],
                    ),
                    small.color(colors.text_tertiary),
                ))
            }))
            .maybe(equilibrium.half_conversion_kelvin.map(|kelvin| {
                Element::text(TextBlock::plain(
                    lab.format(
                        "lab.conditions.equilibrium.half",
                        &[("celsius", DecimalFormat::format(LabConditions::celsius_of(kelvin), 0, 0, language).into())],
                    ),
                    small.color(colors.text_tertiary),
                ))
            }));
        let curve = focused.conditions.curve.clone().unwrap_or_default();
        let percent = |values: Option<Vec<Option<f64>>>| {
            values.unwrap_or_default().into_iter().map(|value| value.map(|value| value * 100.0)).collect()
        };
        let chart = TemperatureChart {
            kelvins: curve.kelvins.clone(),
            series: vec![
                ChartSeries { values: percent(curve.conversions_at_tenth_pressure), emphasis: ChartEmphasis::Tertiary },
                ChartSeries {
                    values: percent(curve.conversions_at_tenfold_pressure),
                    emphasis: ChartEmphasis::Secondary,
                },
                ChartSeries { values: percent(curve.conversions), emphasis: ChartEmphasis::Primary },
            ],
            minimum: 0.0,
            maximum: 100.0,
            ticks: Self::PERCENT_TICKS
                .iter()
                .map(|value| ChartTick { value: *value, label: format!("{value}%") })
                .collect(),
            marker_kelvin: focused.kelvin,
            marker_value: verdict.and_then(|verdict| verdict.conversion).map(|conversion| conversion * 100.0),
            label: lab.format("lab.conditions.equilibrium.chart", &[("pressure", current_pressure.clone().into())]),
        };
        let legend = Element::container().row().wrapping().gap(DesignTokens::SPACE_3).access_hidden().children(
            [
                (current_pressure.clone(), ChartEmphasis::Primary),
                (pressure(focused.kilopascals * 10.0), ChartEmphasis::Secondary),
                (pressure(focused.kilopascals / 10.0), ChartEmphasis::Tertiary),
            ]
            .into_iter()
            .map(|(label, emphasis)| Self::legend_key(style, lab, &label, emphasis)),
        );
        let hint = Self::pressure_hint_of(focused, equilibrium);
        let hints = Element::container()
            .column()
            .gap(DesignTokens::SPACE_1)
            .padding_sides(0.0, 0.0, 0.0, DesignTokens::SPACE_4)
            .role(Role::List)
            .child(Self::hint(
                style,
                lab.text(if equilibrium.enthalpy_kilojoules_per_mole > 0.0 {
                    "lab.conditions.equilibrium.heat.toProducts"
                } else {
                    "lab.conditions.equilibrium.heat.toReactants"
                }),
            ))
            .child(Self::hint(
                style,
                lab.format(
                    &format!("lab.conditions.equilibrium.pressure.{}", hint.key),
                    &[("reactants", hint.reactant_gas.into()), ("products", hint.product_gas.into())],
                ),
            ));
        let amounts = Element::container().column().gap(DesignTokens::SPACE_1).role(Role::List).children(
            Self::amounts_of(focused, equilibrium)
                .into_iter()
                .enumerate()
                .map(|(index, amount)| Self::amount_row(style, lab, key.child("amount").indexed(index), &amount)),
        );

        Element::container()
            .column()
            .gap(DesignTokens::SPACE_2)
            .role(Role::Region)
            .label(lab.text("lab.conditions.equilibrium.title"))
            .child(Element::text(TextBlock::plain(
                lab.text("lab.conditions.equilibrium.title"),
                style.sans(DesignTokens::TEXT_SM, 1.5).weight(600).color(colors.text_primary),
            )))
            .child(
                Element::text(TextBlock::plain(
                    lean_text,
                    small.color(if lean_key == Some("reactants") { colors.warning } else { colors.text_primary }),
                ))
                .live(LiveRegion::Polite),
            )
            .child(numbers)
            .child(TemperatureChartView::build(style, &chart))
            .child(legend)
            .child(hints)
            .child(Element::text(TextBlock::plain(
                lab.text("lab.conditions.equilibrium.bench"),
                style.sans(DesignTokens::TEXT_XS, 1.5).weight(600).color(colors.text_primary),
            )))
            .child(amounts)
    }

    fn legend_key(style: &ShellStyle, lab: &Lab, pressure: &str, emphasis: ChartEmphasis) -> Element<LabMessage> {
        let colors = &style.colors;
        let stroke = match emphasis {
            ChartEmphasis::Primary => ShapeStroke::new(colors.accent, Self::LEGEND_STROKE),
            ChartEmphasis::Secondary => ShapeStroke::new(colors.text_tertiary, Self::LEGEND_STROKE)
                .dashed(&BorderDash::pattern(Self::LEGEND_LINE, Self::LEGEND_STROKE, false)),
            ChartEmphasis::Tertiary => ShapeStroke::new(colors.text_tertiary, Self::LEGEND_STROKE)
                .dashed(&BorderDash::pattern(Self::LEGEND_LINE, Self::LEGEND_STROKE, true)),
        };
        let line = Drawing::new(
            Self::LEGEND_LINE,
            Self::LEGEND_STROKE,
            vec![DrawingShape::stroked(
                vec![
                    PathStep::MoveTo { left: 0.0, top: Self::LEGEND_STROKE / 2.0 },
                    PathStep::LineTo { left: Self::LEGEND_LINE, top: Self::LEGEND_STROKE / 2.0 },
                ],
                stroke,
            )],
        );

        Element::container()
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_1)
            .child(Element::drawing(line).size(Self::LEGEND_LINE, Self::LEGEND_STROKE).shrink(0.0))
            .child(Element::text(
                TextBlock::plain(
                    lab.format("lab.conditions.equilibrium.atPressure", &[("pressure", pressure.into())]),
                    style.sans(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary),
                )
                .single_line(),
            ))
    }

    fn hint(style: &ShellStyle, text: String) -> Element<LabMessage> {
        let color = style.colors.text_secondary;
        let small = style.sans(DesignTokens::TEXT_XS, 1.5).color(color);

        Element::container()
            .role(Role::ListItem)
            .child(Element::text(TextBlock::plain("\u{2022}", small).single_line()).absolute().inset(
                Some(0.0),
                None,
                None,
                Some(-DesignTokens::SPACE_3),
            ))
            .child(Element::text(TextBlock::plain(text, small)))
    }

    fn amount_row(style: &ShellStyle, lab: &Lab, key: ElementKey, amount: &SpeciesAmount) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let bar = Element::container()
            .height(Self::BAR_HEIGHT)
            .background(colors.surface_hover)
            .radius(DesignTokens::RADIUS_FULL)
            .access_hidden()
            .child(
                Element::container()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some(0.0))
                    .width_percent(amount.equilibrium_share / 100.0)
                    .background(colors.accent)
                    .radius(DesignTokens::RADIUS_FULL)
                    .transition(style.quick()),
            )
            .child(
                Element::container()
                    .absolute()
                    .inset(Some(-Self::NOW_OVERHANG), None, Some(-Self::NOW_OVERHANG), None)
                    .left_percent(amount.now_share / 100.0)
                    .shift_by_own_size(-0.5, 0.0)
                    .width(Self::NOW_WIDTH)
                    .background(colors.text_primary),
            );
        let moles = lab.format(
            "lab.conditions.equilibrium.amount",
            &[
                ("now", DecimalFormat::format(amount.now, 0, 2, language).into()),
                ("settled", DecimalFormat::format(amount.at_equilibrium, 0, 2, language).into()),
            ],
        );
        let add_label =
            lab.format("lab.conditions.equilibrium.addOne", &[("name", amount.participant.name.clone().into())]);

        Element::container()
            .grid(vec![length(Self::FORMULA_COLUMN), fr(1.0), auto(), auto()], Vec::new())
            .align_items(AlignItems::CENTER)
            .gap(DesignTokens::SPACE_2)
            .role(Role::ListItem)
            .child(ChemFormulaView::build(
                style,
                &amount.participant.formula,
                0,
                None,
                style.sans(DesignTokens::TEXT_XS, 1.5),
            ))
            .child(bar)
            .child(Element::text(
                TextBlock::plain(moles, style.mono(DesignTokens::TEXT_2XS, 1.5).color(colors.text_secondary))
                    .single_line(),
            ))
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("add"),
                    ControlSize::Small,
                    reaction_lab_ui::IconName::Plus,
                    &add_label,
                    LabMessage::AddOneOf {
                        substance_id: amount.participant.substance_id.clone(),
                        name: amount.participant.name.clone(),
                    },
                ),
                lab.run_active(),
            ))
    }

    fn amounts_of(focused: &FocusedConditions, equilibrium: &ReactionEquilibrium) -> Vec<SpeciesAmount> {
        let rows: Vec<(f64, f64)> = focused
            .reaction
            .participants
            .iter()
            .enumerate()
            .map(|(index, _)| {
                (
                    focused.moles_now.get(index).copied().unwrap_or(0.0),
                    equilibrium.moles_at_equilibrium.get(index).copied().unwrap_or(0.0).max(0.0),
                )
            })
            .collect();
        let largest =
            rows.iter().fold(Self::SMALLEST_AMOUNT, |largest, (now, settled)| largest.max(*now).max(*settled));

        focused
            .reaction
            .participants
            .iter()
            .zip(rows)
            .map(|(participant, (now, at_equilibrium))| SpeciesAmount {
                participant: participant.clone(),
                now,
                at_equilibrium,
                now_share: (now / largest * 100.0) as f32,
                equilibrium_share: (at_equilibrium / largest * 100.0) as f32,
            })
            .collect()
    }

    fn pressure_hint_of(focused: &FocusedConditions, equilibrium: &ReactionEquilibrium) -> PressureHint {
        let mut reactant_gas = 0;
        let mut product_gas = 0;

        for (index, participant) in focused.reaction.participants.iter().enumerate() {
            if equilibrium.phases.get(index) == Some(&StandardState::Gas) {
                if participant.role == ParticipantRole::Reactant {
                    reactant_gas += participant.coefficient;
                } else {
                    product_gas += participant.coefficient;
                }
            }
        }

        let key = if reactant_gas + product_gas == 0 {
            "noGas"
        } else if reactant_gas == product_gas {
            "balanced"
        } else if product_gas < reactant_gas {
            "toProducts"
        } else {
            "toReactants"
        };

        PressureHint { key, reactant_gas, product_gas }
    }
}
