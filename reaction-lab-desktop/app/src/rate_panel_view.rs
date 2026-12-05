use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{DesignTokens, Element, TextBlock};

use crate::chart_emphasis::ChartEmphasis;
use crate::chart_series::ChartSeries;
use crate::chart_tick::ChartTick;
use crate::conditions_format::ConditionsFormat;
use crate::decimal_format::DecimalFormat;
use crate::focused_conditions::FocusedConditions;
use crate::lab::Lab;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::reaction_kinetics::ReactionKinetics;
use crate::shell_style::ShellStyle;
use crate::temperature_chart::TemperatureChart;
use crate::temperature_chart_view::TemperatureChartView;

pub(crate) struct RatePanelView;

impl RatePanelView {
    const DECADES_PER_TICK: f64 = 10.0;

    pub(crate) fn build(
        style: &ShellStyle,
        lab: &Lab,
        focused: &FocusedConditions,
        kinetics: &ReactionKinetics,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let small = style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary);
        let shares = focused.conditions.curve.as_ref().and_then(|curve| curve.log10_shares_over_barrier.clone());
        let lowest_value = shares
            .as_ref()
            .map_or(kinetics.log10_share_over_barrier, |shares| shares.iter().copied().fold(f64::INFINITY, f64::min));
        let lowest =
            (-Self::DECADES_PER_TICK).min((lowest_value / Self::DECADES_PER_TICK).floor() * Self::DECADES_PER_TICK);
        let step = (-lowest / Self::DECADES_PER_TICK / 3.0).ceil() * Self::DECADES_PER_TICK;
        let mut ticks = Vec::new();
        let mut value = 0.0;

        while value >= lowest {
            ticks.push(ChartTick {
                value,
                label: if value == 0.0 {
                    "1".to_string()
                } else {
                    format!("10{}", ConditionsFormat::superscript_of(value))
                },
            });
            value -= step;
        }

        let chart = TemperatureChart {
            kelvins: focused.conditions.curve.as_ref().map(|curve| curve.kelvins.clone()).unwrap_or_default(),
            series: vec![ChartSeries {
                values: shares.unwrap_or_default().into_iter().map(Some).collect(),
                emphasis: ChartEmphasis::Primary,
            }],
            minimum: lowest,
            maximum: 0.0,
            ticks,
            marker_kelvin: focused.kelvin,
            marker_value: Some(kinetics.log10_share_over_barrier),
            label: lab.text("lab.conditions.rate.chart"),
        };
        let barrier = focused
            .reaction
            .activation_energy_kilojoules_per_mole
            .map(|value| DecimalFormat::format(value, 0, 1, language))
            .unwrap_or_default();

        Element::container()
            .column()
            .gap(DesignTokens::SPACE_2)
            .role(Role::Region)
            .label(lab.text("lab.conditions.rate.title"))
            .child(Element::text(TextBlock::plain(
                lab.text("lab.conditions.rate.title"),
                style.sans(DesignTokens::TEXT_SM, 1.5).weight(600).color(colors.text_primary),
            )))
            .child(Element::text(TextBlock::plain(
                lab.format("lab.conditions.rate.barrier", &[("value", barrier.into())]),
                small,
            )))
            .child(Element::text(TextBlock::plain(
                lab.format(
                    "lab.conditions.rate.share",
                    &[
                        ("celsius", LabConditions::celsius_of(focused.kelvin).into()),
                        ("count", ConditionsFormat::power_of_ten(-kinetics.log10_share_over_barrier, language).into()),
                    ],
                ),
                small.color(colors.text_primary),
            )))
            .child(Element::text(TextBlock::plain(
                lab.format(
                    "lab.conditions.rate.factor",
                    &[("factor", ConditionsFormat::power_of_ten(kinetics.log10_rate_factor, language).into())],
                ),
                small,
            )))
            .maybe(kinetics.log10_collision_factor.map(|factor| {
                Element::text(TextBlock::plain(
                    lab.format(
                        "lab.conditions.rate.collisions",
                        &[("factor", ConditionsFormat::power_of_ten(factor, language).into())],
                    ),
                    small,
                ))
            }))
            .child(TemperatureChartView::build(style, &chart))
    }
}
