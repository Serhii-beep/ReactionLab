use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{DesignTokens, Drawing, DrawingShape, Element, PathStep, ShapeStroke, TextBlock};

use crate::decimal_format::DecimalFormat;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::rounded_rect_path::RoundedRectPath;
use crate::shell_style::ShellStyle;
use crate::water_calorimetry::WaterCalorimetry;

pub(crate) struct WaterThermometerView;

impl WaterThermometerView {
    const WIDTH: f32 = 44.0;
    const HEIGHT: f32 = 136.0;
    const BULB_CENTER_TOP: f64 = 122.0;
    const FREEZING_TOP: f64 = 114.0;
    const BOILING_TOP: f64 = 10.0;
    const GLASS_LEFT: f32 = 17.0;
    const GLASS_TOP: f32 = 4.0;
    const GLASS_WIDTH: f32 = 10.0;
    const GLASS_HEIGHT: f32 = 118.0;
    const LIQUID_LEFT: f32 = 19.5;
    const LIQUID_WIDTH: f32 = 5.0;
    const BULB_CENTER_LEFT: f32 = 22.0;
    const BULB_RADIUS: f32 = 8.0;
    const TICK_END: f32 = 15.0;

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, calorimetry: &WaterCalorimetry) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let reading = calorimetry.reading_at(lab.run.elapsed_seconds);
        let tone =
            if calorimetry.end_celsius >= calorimetry.start_celsius { colors.energy_exo } else { colors.energy_endo };
        let digits = if reading.boiling || reading.freezing { 0 } else { 1 };
        let value = DecimalFormat::format(reading.celsius, digits, digits, language);
        let change_kelvin = reading.celsius - calorimetry.start_celsius;
        let sign = if change_kelvin < 0.0 { "-" } else { "+" };
        let change = DecimalFormat::format(change_kelvin.abs(), 1, 1, language);
        let label = if reading.boiling {
            lab.format("lab.run.thermometer.labelBoiling", &[("value", value.clone().into())])
        } else if reading.freezing {
            lab.format("lab.run.thermometer.labelFreezing", &[("value", value.clone().into())])
        } else {
            lab.format(
                "lab.run.thermometer.label",
                &[
                    ("value", value.clone().into()),
                    ("sign", sign.into()),
                    ("change", change.clone().into()),
                    ("start", DecimalFormat::format(calorimetry.start_celsius, 1, 1, language).into()),
                ],
            )
        };
        let tube_top = |celsius: f64| {
            let share = (celsius - WaterCalorimetry::FREEZING_CELSIUS)
                / (calorimetry.boiling_celsius - WaterCalorimetry::FREEZING_CELSIUS);

            Self::tenth(Self::FREEZING_TOP + share * (Self::BOILING_TOP - Self::FREEZING_TOP))
        };
        let tick =
            |top: f32, left: f32| vec![PathStep::MoveTo { left, top }, PathStep::LineTo { left: Self::TICK_END, top }];
        let scale: Vec<PathStep> = [
            WaterCalorimetry::FREEZING_CELSIUS,
            (WaterCalorimetry::FREEZING_CELSIUS + calorimetry.boiling_celsius) / 2.0,
            calorimetry.boiling_celsius,
        ]
        .into_iter()
        .flat_map(|celsius| tick(tube_top(celsius), 10.0))
        .collect();
        let liquid_top = tube_top(reading.celsius) as f64;
        let liquid_top = (liquid_top as f32).min(Self::BULB_CENTER_TOP as f32);
        let shapes = vec![
            DrawingShape {
                steps: RoundedRectPath::steps(
                    Self::GLASS_LEFT,
                    Self::GLASS_TOP,
                    Self::GLASS_WIDTH,
                    Self::GLASS_HEIGHT,
                    Self::GLASS_WIDTH / 2.0,
                ),
                fill: Some(colors.surface_raised),
                stroke: Some(ShapeStroke::new(colors.border_strong, 1.0)),
                clip: None,
            },
            DrawingShape::stroked(scale, ShapeStroke::new(colors.border_strong, 1.0)),
            DrawingShape::stroked(
                tick(tube_top(calorimetry.start_celsius), 6.0),
                ShapeStroke::new(colors.text_secondary, 1.5),
            ),
            DrawingShape::filled(
                RoundedRectPath::steps(
                    Self::LIQUID_LEFT,
                    liquid_top,
                    Self::LIQUID_WIDTH,
                    Self::BULB_CENTER_TOP as f32 - liquid_top,
                    Self::LIQUID_WIDTH / 2.0,
                ),
                tone,
            ),
            DrawingShape {
                steps: vec![PathStep::Circle {
                    left: Self::BULB_CENTER_LEFT,
                    top: Self::BULB_CENTER_TOP as f32,
                    radius: Self::BULB_RADIUS,
                }],
                fill: Some(tone),
                stroke: Some(ShapeStroke::new(colors.border_strong, 1.0)),
                clip: None,
            },
        ];
        let change_text = if reading.boiling {
            lab.text("lab.run.thermometer.boils")
        } else if reading.freezing {
            lab.text("lab.run.thermometer.freezes")
        } else {
            lab.format("lab.run.thermometer.change", &[("sign", sign.into()), ("value", change.into())])
        };

        Element::container()
            .column()
            .center_items()
            .gap(DesignTokens::SPACE_0_5)
            .width(Self::WIDTH)
            .child(
                Element::drawing(Drawing::new(Self::WIDTH, Self::HEIGHT, shapes).with_bleed(1.0))
                    .size(Self::WIDTH, Self::HEIGHT)
                    .role(Role::Image)
                    .label(label),
            )
            .child(
                Element::text(
                    TextBlock::plain(
                        lab.format("lab.run.thermometer.reading", &[("value", value.into())]),
                        style.mono(DesignTokens::TEXT_2XS, 1.5).weight(500).tabular().color(tone),
                    )
                    .single_line(),
                )
                .access_hidden(),
            )
            .child(
                Element::text(
                    TextBlock::plain(change_text, style.sans(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary))
                        .single_line(),
                )
                .access_hidden(),
            )
    }

    fn tenth(value: f64) -> f32 {
        ((value * 10.0).round() / 10.0) as f32
    }
}
