use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{DesignTokens, Drawing, DrawingShape, Element, Paint, PathStep, ShapeStroke, Transition};

use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct SpinnerView;

impl SpinnerView {
    const VIEW_WIDTH: f32 = 48.0;
    const VIEW_HEIGHT: f32 = 32.0;
    const SMALL_WIDTH: f32 = 24.0;
    const SMALL_HEIGHT: f32 = 16.0;
    const FLASK_SCALE: f64 = 0.8;
    const STROKE: f32 = 2.0;
    const STREAM_STROKE: f32 = 1.4;
    const LIQUID_OPACITY: f32 = 0.28;
    const FLASK_CLIP: &str = "M10 2v6L4.6 18.6a1.6 1.6 0 0 0 1.4 3.4h12a1.6 1.6 0 0 0 1.4-3.4L14 8V2z";
    const FLASK_OUTLINE: &str =
        "M14 2v6a2 2 0 0 0 .245.96l5.51 10.08A2 2 0 0 1 18 22H6a2 2 0 0 1-1.755-2.96l5.51-10.08A2 2 0 0 0 10 8V2";
    const FLASK_RIM: &str = "M8.5 2h7";
    const LIQUID_BODY: &str = "M-22 1.93h44v24h-44z";
    const LIQUID_SURFACE: &str = "M-22 1.93h44";
    const STREAM: &str = "M30.8 10.1C32.2 10.4 33.6 12.2 33.6 15.4";

    pub(crate) fn small(style: &ShellStyle, label: &str) -> Element<LabMessage> {
        let color = style.colors.text_primary;
        let pixels_per_unit = Self::SMALL_WIDTH / Self::VIEW_WIDTH;
        let flask_a = Self::chain(&[
            Self::translate(14.4, 15.0),
            Self::translate(16.2, -5.0),
            Self::rotate(100.0),
            Self::translate(-9.6, -1.6),
            Self::scale(Self::FLASK_SCALE),
        ]);
        let flask_b =
            Self::chain(&[Self::translate(33.6, 15.0), Self::translate(-9.6, -1.6), Self::scale(Self::FLASK_SCALE)]);
        let liquid_a =
            Self::chain(&[flask_a, Self::translate(12.0, 10.07), Self::rotate(-100.0), Self::translate(0.0, 0.6)]);
        let liquid_b = Self::chain(&[flask_b, Self::translate(12.0, 10.07), Self::translate(0.0, 2.6)]);
        let flask_stroke = ShapeStroke::new(color, Self::STROKE * Self::FLASK_SCALE as f32 * pixels_per_unit).rounded();
        let mut shapes = Vec::new();

        for (flask, liquid) in [(flask_a, liquid_a), (flask_b, liquid_b)] {
            let clip = PathStep::from_svg(Self::FLASK_CLIP, flask);

            shapes.push(
                DrawingShape::filled(
                    PathStep::from_svg(Self::LIQUID_BODY, liquid),
                    color.with_alpha(color.alpha * Self::LIQUID_OPACITY),
                )
                .clipped(clip.clone()),
            );
            shapes.push(
                DrawingShape::stroked(PathStep::from_svg(Self::LIQUID_SURFACE, liquid), flask_stroke.clone())
                    .clipped(clip),
            );
            shapes.push(DrawingShape::stroked(PathStep::from_svg(Self::FLASK_OUTLINE, flask), flask_stroke.clone()));
            shapes.push(DrawingShape::stroked(PathStep::from_svg(Self::FLASK_RIM, flask), flask_stroke.clone()));
        }

        shapes.push(DrawingShape::stroked(
            PathStep::from_svg(Self::STREAM, Self::translate(0.0, 0.0)),
            ShapeStroke::new(color, Self::STREAM_STROKE * pixels_per_unit).rounded(),
        ));

        Element::drawing(Drawing::new(Self::VIEW_WIDTH, Self::VIEW_HEIGHT, shapes).with_bleed(2.0))
            .size(Self::SMALL_WIDTH, Self::SMALL_HEIGHT)
            .shrink(0.0)
            .enter_from(
                Paint::default().opacity(0.0),
                Transition::new(DesignTokens::DURATION_FAST, Transition::STANDARD).delayed(DesignTokens::DELAY_BUSY),
            )
            .role(Role::Image)
            .label(label)
    }

    fn translate(left: f64, top: f64) -> [f64; 6] {
        [1.0, 0.0, 0.0, 1.0, left, top]
    }

    fn scale(factor: f64) -> [f64; 6] {
        [factor, 0.0, 0.0, factor, 0.0, 0.0]
    }

    fn rotate(degrees: f64) -> [f64; 6] {
        let (sine, cosine) = degrees.to_radians().sin_cos();

        [cosine, sine, -sine, cosine, 0.0, 0.0]
    }

    fn chain(transforms: &[[f64; 6]]) -> [f64; 6] {
        transforms.iter().fold(Self::translate(0.0, 0.0), |outer, inner| {
            let [a, b, c, d, e, f] = outer;
            let [g, h, i, j, k, l] = *inner;

            [a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f]
        })
    }
}
