use reaction_lab_ui::PathStep;

pub(crate) struct RoundedRectPath;

impl RoundedRectPath {
    const CIRCLE_BEND: f32 = 0.552_284_8;

    pub(crate) fn steps(left: f32, top: f32, width: f32, height: f32, radius: f32) -> Vec<PathStep> {
        let radius = radius.min(width / 2.0).min(height / 2.0).max(0.0);
        let right = left + width;
        let bottom = top + height;
        let bend = radius * Self::CIRCLE_BEND;

        vec![
            PathStep::MoveTo { left: left + radius, top },
            PathStep::LineTo { left: right - radius, top },
            PathStep::CubicTo {
                first_left: right - radius + bend,
                first_top: top,
                second_left: right,
                second_top: top + radius - bend,
                left: right,
                top: top + radius,
            },
            PathStep::LineTo { left: right, top: bottom - radius },
            PathStep::CubicTo {
                first_left: right,
                first_top: bottom - radius + bend,
                second_left: right - radius + bend,
                second_top: bottom,
                left: right - radius,
                top: bottom,
            },
            PathStep::LineTo { left: left + radius, top: bottom },
            PathStep::CubicTo {
                first_left: left + radius - bend,
                first_top: bottom,
                second_left: left,
                second_top: bottom - radius + bend,
                left,
                top: bottom - radius,
            },
            PathStep::LineTo { left, top: top + radius },
            PathStep::CubicTo {
                first_left: left,
                first_top: top + radius - bend,
                second_left: left + radius - bend,
                second_top: top,
                left: left + radius,
                top,
            },
            PathStep::Close,
        ]
    }
}
