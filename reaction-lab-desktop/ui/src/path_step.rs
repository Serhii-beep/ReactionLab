use kurbo::{Affine, BezPath, PathEl, Point};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathStep {
    MoveTo { left: f32, top: f32 },
    LineTo { left: f32, top: f32 },
    QuadTo { control_left: f32, control_top: f32, left: f32, top: f32 },
    CubicTo { first_left: f32, first_top: f32, second_left: f32, second_top: f32, left: f32, top: f32 },
    Close,
    Circle { left: f32, top: f32, radius: f32 },
}

impl PathStep {
    pub fn from_svg(data: &str, transform: [f64; 6]) -> Vec<Self> {
        let Ok(path) = BezPath::from_svg(data) else {
            return Vec::new();
        };
        let affine = Affine::new(transform);
        let placed = |point: Point| {
            let moved = affine * point;

            (moved.x as f32, moved.y as f32)
        };

        path.elements()
            .iter()
            .map(|element| match *element {
                PathEl::MoveTo(point) => {
                    let (left, top) = placed(point);

                    Self::MoveTo { left, top }
                }
                PathEl::LineTo(point) => {
                    let (left, top) = placed(point);

                    Self::LineTo { left, top }
                }
                PathEl::QuadTo(control, point) => {
                    let (control_left, control_top) = placed(control);
                    let (left, top) = placed(point);

                    Self::QuadTo { control_left, control_top, left, top }
                }
                PathEl::CurveTo(first, second, point) => {
                    let (first_left, first_top) = placed(first);
                    let (second_left, second_top) = placed(second);
                    let (left, top) = placed(point);

                    Self::CubicTo { first_left, first_top, second_left, second_top, left, top }
                }
                PathEl::ClosePath => Self::Close,
            })
            .collect()
    }
}
