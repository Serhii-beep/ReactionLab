use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Stroke, StrokeDash, Transform,
};

use crate::drawing::Drawing;
use crate::path_step::PathStep;
use crate::rgba::Rgba;

pub(crate) struct DrawingRaster;

impl DrawingRaster {
    pub(crate) fn rasterize(drawing: &Drawing, width: u32, height: u32, unit: f32) -> Option<Vec<u8>> {
        let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
        let margin = drawing.bleed * unit;
        let place = Placement {
            margin,
            horizontal: (width as f32 - 2.0 * margin) / drawing.view_width.max(f32::EPSILON),
            vertical: (height as f32 - 2.0 * margin) / drawing.view_height.max(f32::EPSILON),
            unit,
        };

        for shape in &drawing.shapes {
            let Some(path) = place.path_of(&shape.steps) else {
                continue;
            };
            let mask = shape.clip.as_ref().and_then(|clip| {
                let clip_path = place.path_of(clip)?;
                let mut mask = Mask::new(pixmap.width(), pixmap.height())?;

                mask.fill_path(&clip_path, FillRule::Winding, true, Transform::identity());

                Some(mask)
            });

            if let Some(fill) = shape.fill {
                pixmap.fill_path(&path, &Self::paint_of(fill), FillRule::Winding, Transform::identity(), mask.as_ref());
            }

            if let Some(outline) = &shape.stroke {
                let stroke = Stroke {
                    width: outline.width * unit,
                    line_cap: if outline.round { LineCap::Round } else { LineCap::Butt },
                    line_join: if outline.round { LineJoin::Round } else { LineJoin::Miter },
                    dash: (!outline.dash.is_empty())
                        .then(|| {
                            StrokeDash::new(
                                outline.dash.iter().map(|length| length * unit).collect(),
                                outline.dash_offset * unit,
                            )
                        })
                        .flatten(),
                    ..Stroke::default()
                };

                pixmap.stroke_path(
                    &path,
                    &Self::paint_of(outline.color),
                    &stroke,
                    Transform::identity(),
                    mask.as_ref(),
                );
            }
        }

        Some(pixmap.take())
    }

    fn paint_of(color: Rgba) -> Paint<'static> {
        let mut paint = Paint::default();

        paint.set_color(Color::from_rgba(color.red, color.green, color.blue, color.alpha).unwrap_or(Color::BLACK));
        paint.anti_alias = true;

        paint
    }
}

struct Placement {
    margin: f32,
    horizontal: f32,
    vertical: f32,
    unit: f32,
}

impl Placement {
    fn path_of(&self, steps: &[PathStep]) -> Option<Path> {
        let mut builder = PathBuilder::new();
        let left = |value: f32| self.margin + value * self.horizontal;
        let top = |value: f32| self.margin + value * self.vertical;

        for step in steps {
            match *step {
                PathStep::MoveTo { left: x, top: y } => builder.move_to(left(x), top(y)),
                PathStep::LineTo { left: x, top: y } => builder.line_to(left(x), top(y)),
                PathStep::QuadTo { control_left, control_top, left: x, top: y } => {
                    builder.quad_to(left(control_left), top(control_top), left(x), top(y));
                }
                PathStep::CubicTo { first_left, first_top, second_left, second_top, left: x, top: y } => {
                    builder.cubic_to(
                        left(first_left),
                        top(first_top),
                        left(second_left),
                        top(second_top),
                        left(x),
                        top(y),
                    );
                }
                PathStep::Close => builder.close(),
                PathStep::Circle { left: x, top: y, radius } => {
                    builder.push_circle(left(x), top(y), radius * self.unit);
                }
            }
        }

        builder.finish()
    }
}
