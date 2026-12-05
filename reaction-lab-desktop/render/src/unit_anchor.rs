#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitAnchor {
    pub center_x: f64,
    pub center_y: f64,
    pub radius_pixels: f64,
    pub viewport_width: f64,
    pub viewport_height: f64,
    pub on_screen: bool,
}
