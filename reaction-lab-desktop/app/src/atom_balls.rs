use reaction_lab_render::wgpu::Color;

use crate::element_summary::ElementSummary;

pub(crate) struct AtomBalls;

impl AtomBalls {
    const BALL_BASE: f64 = 0.22;
    const BALL_SCALE: f64 = 0.32;
    const FALLBACK_COVALENT_ANGSTROM: f64 = 0.75;
    const FALLBACK_COLOR: &str = "#909090";

    pub(crate) fn radius_of(radius_angstrom: f64) -> f64 {
        Self::BALL_BASE + Self::BALL_SCALE * radius_angstrom
    }

    pub(crate) fn covalent_radius_of(element: Option<&ElementSummary>) -> f64 {
        let picometers = element
            .and_then(|element| element.covalent_radius_picometers)
            .unwrap_or(Self::FALLBACK_COVALENT_ANGSTROM * 100.0);

        Self::radius_of(picometers / 100.0)
    }

    pub(crate) fn color_of(element: Option<&ElementSummary>) -> Color {
        element
            .and_then(|element| Self::hex_color(&element.display_color))
            .or_else(|| Self::hex_color(Self::FALLBACK_COLOR))
            .unwrap_or(Color::BLACK)
    }

    pub(crate) fn hex_color(written: &str) -> Option<Color> {
        let digits = written.strip_prefix('#')?;
        let channels: Vec<u8> = match digits.len() {
            6 => (0..3)
                .map(|index| u8::from_str_radix(&digits[index * 2..index * 2 + 2], 16).ok())
                .collect::<Option<_>>()?,
            3 => (0..3)
                .map(|index| u8::from_str_radix(&digits[index..=index], 16).ok().map(|digit| digit * 17))
                .collect::<Option<_>>()?,
            _ => return None,
        };
        let linear = |channel: u8| {
            let encoded = f64::from(channel) / 255.0;

            if encoded < 0.04045 { encoded * 0.0773993808 } else { (encoded * 0.9478672986 + 0.0521327014).powf(2.4) }
        };

        Some(Color { r: linear(channels[0]), g: linear(channels[1]), b: linear(channels[2]), a: 1.0 })
    }
}
