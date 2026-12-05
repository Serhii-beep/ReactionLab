use crate::value_spread::ValueSpread;

pub(crate) struct SparkStyle {
    pub(crate) count_at_full_heat: f64,
    pub(crate) delay_seconds: ValueSpread,
    pub(crate) speed_angstrom_per_second: ValueSpread,
    pub(crate) drag_per_second: f64,
    pub(crate) lift_angstrom_per_second_squared: f64,
    pub(crate) cooling_seconds: ValueSpread,
    pub(crate) width_pixels: ValueSpread,
}

impl SparkStyle {
    pub(crate) const CONTACT: Self = Self {
        count_at_full_heat: 10.0,
        delay_seconds: ValueSpread { minimum: 0.0, maximum: 0.04 },
        speed_angstrom_per_second: ValueSpread { minimum: 1.5, maximum: 4.0 },
        drag_per_second: 1.8,
        lift_angstrom_per_second_squared: -2.0,
        cooling_seconds: ValueSpread { minimum: 0.15, maximum: 0.25 },
        width_pixels: ValueSpread { minimum: 1.2, maximum: 2.2 },
    };
    pub(crate) const SNAP: Self = Self {
        count_at_full_heat: 6.0,
        delay_seconds: ValueSpread { minimum: 0.0, maximum: 0.03 },
        speed_angstrom_per_second: ValueSpread { minimum: 2.0, maximum: 4.5 },
        drag_per_second: 1.6,
        lift_angstrom_per_second_squared: -2.5,
        cooling_seconds: ValueSpread { minimum: 0.18, maximum: 0.3 },
        width_pixels: ValueSpread { minimum: 1.2, maximum: 2.0 },
    };
    pub(crate) const BURST: Self = Self {
        count_at_full_heat: 36.0,
        delay_seconds: ValueSpread { minimum: -0.02, maximum: 0.05 },
        speed_angstrom_per_second: ValueSpread { minimum: 2.5, maximum: 8.0 },
        drag_per_second: 1.1,
        lift_angstrom_per_second_squared: -4.0,
        cooling_seconds: ValueSpread { minimum: 0.25, maximum: 0.5 },
        width_pixels: ValueSpread { minimum: 1.2, maximum: 2.8 },
    };
    pub(crate) const EMBER: Self = Self {
        count_at_full_heat: 12.0,
        delay_seconds: ValueSpread { minimum: 0.0, maximum: 0.0 },
        speed_angstrom_per_second: ValueSpread { minimum: 0.0, maximum: 0.3 },
        drag_per_second: 3.2,
        lift_angstrom_per_second_squared: 0.35,
        cooling_seconds: ValueSpread { minimum: 0.6, maximum: 1.0 },
        width_pixels: ValueSpread { minimum: 1.1, maximum: 1.8 },
    };
}
