use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Drawing, DrawingShape, Element, Paint, PathStep, ShapeStroke, TextBlock};

use crate::border_dash::BorderDash;
use crate::chart_emphasis::ChartEmphasis;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;
use crate::temperature_chart::TemperatureChart;

pub(crate) struct TemperatureChartView;

impl TemperatureChartView {
    const CELSIUS_TICKS: [f64; 4] = [0.0, 500.0, 1000.0, 1500.0];
    const HOTTEST_CELSIUS: f64 = 1500.0;
    const PLOT_HEIGHT: f32 = 120.0;
    const AXIS_HEIGHT: f32 = 16.0;
    const PADDING_LEFT: f32 = 76.0;
    const PADDING_RIGHT: f32 = 28.0;
    const MARKER: f32 = 10.0;
    const VIEW: f32 = 100.0;
    const BLEED: f32 = 3.0;
    const CURSOR_OPACITY: f32 = 0.6;
    const SECONDARY_DASH: [f32; 2] = [5.0, 4.0];
    const TERTIARY_DASH: [f32; 2] = [1.0, 4.0];

    pub(crate) fn build(style: &ShellStyle, chart: &TemperatureChart) -> Element<LabMessage> {
        let colors = &style.colors;
        let text = style.mono(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary);
        let mut shapes: Vec<DrawingShape> = chart
            .ticks
            .iter()
            .map(|tick| {
                let top = Self::vertical_offset_of(chart, tick.value) as f32;

                DrawingShape::stroked(
                    vec![PathStep::MoveTo { left: 0.0, top }, PathStep::LineTo { left: Self::VIEW, top }],
                    ShapeStroke::new(colors.border_subtle, 1.0),
                )
            })
            .collect();

        for series in &chart.series {
            let steps = Self::steps_of(chart, &series.values);

            if steps.is_empty() {
                continue;
            }

            let stroke = match series.emphasis {
                ChartEmphasis::Primary => ShapeStroke::new(colors.accent, 2.25),
                ChartEmphasis::Secondary => ShapeStroke::new(colors.text_tertiary, 1.25).dashed(&Self::SECONDARY_DASH),
                ChartEmphasis::Tertiary => ShapeStroke::new(colors.text_tertiary, 1.25).dashed(&Self::TERTIARY_DASH),
            };

            shapes.push(DrawingShape::stroked(steps, stroke.rounded()));
        }

        let cursor_share = Self::horizontal_offset_of(chart.marker_kelvin) as f32 / 100.0;
        let cursor_length = Self::PLOT_HEIGHT - 1.0;
        let [dash, gap] = BorderDash::pattern(cursor_length, 1.0, false);
        let dashes = ((cursor_length + gap) / (dash + gap)).round().max(1.0) as usize;
        let cursor = Element::container()
            .absolute()
            .inset(Some(0.0), None, Some(0.0), None)
            .left_percent(cursor_share)
            .width(1.0)
            .opacity(Self::CURSOR_OPACITY)
            .children((0..dashes).map(|index| {
                Element::container()
                    .absolute()
                    .inset(Some(index as f32 * (dash + gap)), None, None, Some(0.0))
                    .size(1.0, dash)
                    .background(colors.accent)
            }));
        let marker = chart.marker_value.map(|value| {
            Element::container()
                .absolute()
                .left_percent(cursor_share)
                .top_percent(Self::vertical_offset_of(chart, value) as f32 / 100.0)
                .shift_by_own_size(-0.5, -0.5)
                .size(Self::MARKER, Self::MARKER)
                .border_width(2.0, 2.0, 2.0, 2.0)
                .paint(
                    Paint::default()
                        .background(colors.accent)
                        .border(Border::all(2.0, colors.surface_raised))
                        .radius(DesignTokens::RADIUS_FULL),
                )
        });
        let values = Element::container()
            .absolute()
            .inset(Some(0.0), None, Some(0.0), Some(-(Self::PADDING_LEFT + DesignTokens::SPACE_1)))
            .width(Self::PADDING_LEFT)
            .children(chart.ticks.iter().map(|tick| {
                Element::text(TextBlock::plain(tick.label.clone(), text).single_line())
                    .absolute()
                    .inset(None, Some(0.0), None, None)
                    .top_percent(Self::vertical_offset_of(chart, tick.value) as f32 / 100.0)
                    .shift_by_own_size(0.0, -0.5)
            }));
        let plot = Element::container()
            .height(Self::PLOT_HEIGHT)
            .border_width(0.0, 0.0, 1.0, 1.0)
            .paint(Paint::default().border(Border {
                top: 0.0,
                right: 0.0,
                bottom: 1.0,
                left: 1.0,
                color: colors.border_strong,
            }))
            .child(
                Element::drawing(Drawing::new(Self::VIEW, Self::VIEW, shapes).with_bleed(Self::BLEED))
                    .absolute()
                    .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0)),
            )
            .child(cursor)
            .maybe(marker)
            .child(values);
        let axis = Element::container().height(Self::AXIS_HEIGHT).children(Self::CELSIUS_TICKS.iter().map(|celsius| {
            Element::text(TextBlock::plain(format!("{celsius} \u{b0}C"), text).single_line())
                .absolute()
                .inset(Some(0.0), None, None, None)
                .left_percent(
                    Self::horizontal_offset_of(celsius + LabConditions::KELVIN_AT_ZERO_CELSIUS) as f32 / 100.0,
                )
                .shift_by_own_size(-0.5, 0.0)
        }));

        Element::container()
            .column()
            .gap(DesignTokens::SPACE_1)
            .padding_sides(0.0, Self::PADDING_RIGHT, 0.0, Self::PADDING_LEFT)
            .role(Role::Image)
            .label(chart.label.clone())
            .child(plot.access_hidden())
            .child(axis.access_hidden())
    }

    fn steps_of(chart: &TemperatureChart, values: &[Option<f64>]) -> Vec<PathStep> {
        let mut steps = Vec::new();
        let mut connected = false;

        for (index, value) in values.iter().enumerate() {
            let (Some(value), Some(kelvin)) = (value, chart.kelvins.get(index)) else {
                connected = false;
                continue;
            };
            let left = Self::rounded(Self::horizontal_offset_of(*kelvin));
            let top = Self::rounded(Self::vertical_offset_of(chart, *value));

            steps.push(if connected { PathStep::LineTo { left, top } } else { PathStep::MoveTo { left, top } });
            connected = true;
        }

        steps
    }

    fn rounded(offset: f64) -> f32 {
        ((offset * 100.0).round() / 100.0) as f32
    }

    fn vertical_offset_of(chart: &TemperatureChart, value: f64) -> f64 {
        let span = chart.maximum - chart.minimum;
        let share = if span == 0.0 { 0.0 } else { (value.clamp(chart.minimum, chart.maximum) - chart.minimum) / span };

        100.0 - share * 100.0
    }

    fn horizontal_offset_of(kelvin: f64) -> f64 {
        let first = LabConditions::KELVIN_AT_ZERO_CELSIUS;
        let last = Self::HOTTEST_CELSIUS + LabConditions::KELVIN_AT_ZERO_CELSIUS;

        ((kelvin.clamp(first, last) - first) / (last - first)) * 100.0
    }
}
