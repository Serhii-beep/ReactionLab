use wgpu::Color;

pub(crate) fn srgb_encode(linear: f64) -> f64 {
    if linear <= 0.0031308 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 }
}

pub(crate) fn srgb_decode(encoded: f64) -> f64 {
    if encoded < 0.04045 { encoded * 0.0773993808 } else { (encoded * 0.9478672986 + 0.0521327014).powf(2.4) }
}

pub(crate) fn as_canvas_paints(color: Color) -> Color {
    let channel = |linear: f64| srgb_decode((srgb_encode(linear).clamp(0.0, 1.0) * 255.0).round() / 255.0);

    Color { r: channel(color.r), g: channel(color.g), b: channel(color.b), a: color.a }
}
