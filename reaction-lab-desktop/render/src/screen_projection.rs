pub(crate) fn projected_radius(radius: f64, distance: f64, field_of_view_degrees: f64, viewport_height: f64) -> f64 {
    (radius / (distance * (field_of_view_degrees.to_radians() / 2.0).tan())) * (viewport_height / 2.0)
}

pub(crate) fn world_per_pixel(distance: f64, field_of_view_degrees: f64, viewport_height: f64) -> f64 {
    (2.0 * distance * (field_of_view_degrees.to_radians() / 2.0).tan()) / viewport_height
}
