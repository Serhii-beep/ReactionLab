use reaction_lab_ui::{Drawing, DrawingShape, PathStep, Rgba};

pub(crate) struct ToastAccent;

impl ToastAccent {
    pub(crate) fn corner(radius: f32, accent_width: f32, border_width: f32, color: Rgba, mirrored: bool) -> Drawing {
        let (radius_value, accent, border) = (f64::from(radius), f64::from(accent_width), f64::from(border_width));
        let outer_share =
            radius_value * ((accent + border) - (2.0 * accent * border).sqrt()) / (accent.powi(2) + border.powi(2));
        let (inner_width, inner_height) = (radius_value - accent, radius_value - border);
        let quadratic = (accent / inner_width).powi(2) + (border / inner_height).powi(2);
        let linear = radius_value * (accent / inner_width.powi(2) + border / inner_height.powi(2));
        let constant = radius_value.powi(2) * (1.0 / inner_width.powi(2) + 1.0 / inner_height.powi(2)) - 1.0;
        let inner_share = (linear - (linear.powi(2) - quadratic * constant).max(0.0).sqrt()) / quadratic;
        let path = format!(
            "M {} {} A {radius_value} {radius_value} 0 0 0 0 {radius_value} L {accent} {radius_value} \
             A {inner_width} {inner_height} 0 0 1 {} {} Z",
            outer_share * accent,
            outer_share * border,
            inner_share * accent,
            inner_share * border,
        );
        let transform =
            if mirrored { [1.0, 0.0, 0.0, -1.0, 0.0, radius_value] } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] };

        Drawing::new(radius, radius, vec![DrawingShape::filled(PathStep::from_svg(&path, transform), color)])
    }
}
