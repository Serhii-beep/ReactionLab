use reaction_lab_ui::{Drawing, DrawingShape, Element, PathStep, Rgba, ShapeStroke};

use crate::lab_message::LabMessage;

pub(crate) struct DashedOutlineView;

impl DashedOutlineView {
    const DASH: [f32; 2] = [2.0, 2.0];
    const LINE: f32 = 1.0;
    const CIRCLE_BEND: f32 = 0.552_284_8;

    pub(crate) fn build(color: Rgba, radius: f32) -> Element<LabMessage> {
        let stroke = ShapeStroke::new(color, Self::LINE).dashed(&Self::DASH);
        let half = Self::LINE / 2.0;
        let line = |horizontal: bool| {
            let steps = if horizontal {
                vec![PathStep::MoveTo { left: 0.0, top: half }, PathStep::LineTo { left: 1.0, top: half }]
            } else {
                vec![PathStep::MoveTo { left: half, top: 0.0 }, PathStep::LineTo { left: half, top: 1.0 }]
            };
            let (width, height) = if horizontal { (1.0, Self::LINE) } else { (Self::LINE, 1.0) };

            Element::drawing(Drawing::new(width, height, vec![DrawingShape::stroked(steps, stroke.clone())]))
        };
        let corner = |left_side: bool, top_side: bool| {
            let (start, end) = match (left_side, top_side) {
                (true, true) => ((half, radius), (radius, half)),
                (false, true) => ((0.0, half), (radius - half, radius)),
                (false, false) => ((radius - half, 0.0), (0.0, radius - half)),
                (true, false) => ((radius, radius - half), (half, 0.0)),
            };
            let bend = (radius - half) * Self::CIRCLE_BEND;
            let (first, second) = match (left_side, top_side) {
                (true, true) => ((half, radius - bend), (radius - bend, half)),
                (false, true) => ((bend, half), (radius - half, radius - bend)),
                (false, false) => ((radius - half, bend), (bend, radius - half)),
                (true, false) => ((radius - bend, radius - half), (half, bend)),
            };

            Element::drawing(
                Drawing::new(
                    radius,
                    radius,
                    vec![DrawingShape::stroked(
                        vec![
                            PathStep::MoveTo { left: start.0, top: start.1 },
                            PathStep::CubicTo {
                                first_left: first.0,
                                first_top: first.1,
                                second_left: second.0,
                                second_top: second.1,
                                left: end.0,
                                top: end.1,
                            },
                        ],
                        stroke.clone(),
                    )],
                )
                .with_bleed(1.0),
            )
            .absolute()
            .size(radius, radius)
        };

        Element::container()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .pointer_through()
            .access_hidden()
            .child(line(true).absolute().inset(Some(0.0), Some(radius), None, Some(radius)).height(Self::LINE))
            .child(line(true).absolute().inset(None, Some(radius), Some(0.0), Some(radius)).height(Self::LINE))
            .child(line(false).absolute().inset(Some(radius), None, Some(radius), Some(0.0)).width(Self::LINE))
            .child(line(false).absolute().inset(Some(radius), Some(0.0), Some(radius), None).width(Self::LINE))
            .child(corner(true, true).inset(Some(0.0), None, None, Some(0.0)))
            .child(corner(false, true).inset(Some(0.0), Some(0.0), None, None))
            .child(corner(false, false).inset(None, Some(0.0), Some(0.0), None))
            .child(corner(true, false).inset(None, None, Some(0.0), Some(0.0)))
    }
}
