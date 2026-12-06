use std::hash::{DefaultHasher, Hash, Hasher};

use crate::drawing_bitmap::DrawingBitmap;
use crate::drawing_shape::DrawingShape;
use crate::path_step::PathStep;

#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub view_width: f32,
    pub view_height: f32,
    pub shapes: Vec<DrawingShape>,
    pub bitmap: Option<DrawingBitmap>,
    pub bleed: f32,
}

impl Drawing {
    pub fn new(view_width: f32, view_height: f32, shapes: Vec<DrawingShape>) -> Self {
        Self { view_width, view_height, shapes, bitmap: None, bleed: 0.0 }
    }

    pub fn bitmap(view_width: f32, view_height: f32, bitmap: DrawingBitmap) -> Self {
        Self { view_width, view_height, shapes: Vec::new(), bitmap: Some(bitmap), bleed: 0.0 }
    }

    pub fn with_bleed(mut self, bleed: f32) -> Self {
        self.bleed = bleed;

        self
    }

    pub(crate) fn content_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();

        if let Some(bitmap) = &self.bitmap {
            bitmap.content_hash.hash(&mut hasher);
        }

        let mut numbers = |values: &[f32]| {
            for value in values {
                value.to_bits().hash(&mut hasher);
            }
        };

        numbers(&[self.view_width, self.view_height, self.bleed]);

        for shape in &self.shapes {
            for steps in std::iter::once(&shape.steps).chain(shape.clip.as_ref()) {
                for step in steps {
                    match *step {
                        PathStep::MoveTo { left, top } => numbers(&[1.0, left, top]),
                        PathStep::LineTo { left, top } => numbers(&[2.0, left, top]),
                        PathStep::QuadTo { control_left, control_top, left, top } => {
                            numbers(&[3.0, control_left, control_top, left, top]);
                        }
                        PathStep::CubicTo { first_left, first_top, second_left, second_top, left, top } => {
                            numbers(&[4.0, first_left, first_top, second_left, second_top, left, top]);
                        }
                        PathStep::Close => numbers(&[5.0]),
                        PathStep::Circle { left, top, radius } => numbers(&[6.0, left, top, radius]),
                    }
                }

                numbers(&[f32::INFINITY]);
            }

            numbers(&shape.fill.map_or([-1.0; 4], |fill| fill.to_array()));

            if let Some(stroke) = &shape.stroke {
                numbers(&stroke.color.to_array());
                numbers(&[stroke.width, stroke.dash_offset, if stroke.round { 1.0 } else { 0.0 }]);
                numbers(&stroke.dash);
            }

            numbers(&[f32::NAN]);
        }

        hasher.finish()
    }
}
