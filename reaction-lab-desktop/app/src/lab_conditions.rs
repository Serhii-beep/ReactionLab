#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LabConditions {
    pub(crate) kelvin: f64,
    pub(crate) kilopascals: f64,
}

impl LabConditions {
    pub(crate) const KELVIN_AT_ZERO_CELSIUS: f64 = 273.15;
    pub(crate) const STANDARD_KELVIN: f64 = 298.15;
    pub(crate) const STANDARD_KILOPASCALS: f64 = 101.325;
    pub(crate) const COLDEST_KELVIN: f64 = 273.15;
    pub(crate) const HOTTEST_KELVIN: f64 = 1773.15;
    pub(crate) const LOWEST_KILOPASCALS: f64 = 1.01325;
    pub(crate) const HIGHEST_KILOPASCALS: f64 = 101_325.0;

    pub(crate) fn standard() -> Self {
        Self { kelvin: Self::STANDARD_KELVIN, kilopascals: Self::STANDARD_KILOPASCALS }
    }

    pub(crate) fn is_standard(&self) -> bool {
        self.kelvin == Self::STANDARD_KELVIN && self.kilopascals == Self::STANDARD_KILOPASCALS
    }

    pub(crate) fn celsius(&self) -> f64 {
        Self::celsius_of(self.kelvin)
    }

    pub(crate) fn set_kelvin(&mut self, kelvin: f64) {
        self.kelvin = kelvin.clamp(Self::COLDEST_KELVIN, Self::HOTTEST_KELVIN);
    }

    pub(crate) fn set_kilopascals(&mut self, kilopascals: f64) {
        self.kilopascals = kilopascals.clamp(Self::LOWEST_KILOPASCALS, Self::HIGHEST_KILOPASCALS);
    }

    pub(crate) fn celsius_of(kelvin: f64) -> f64 {
        (kelvin - Self::KELVIN_AT_ZERO_CELSIUS + 0.5).floor()
    }

    pub(crate) fn water_boiling_kelvin_at(kilopascals: f64) -> f64 {
        const NORMAL_BOILING_KELVIN: f64 = 373.15;
        const CRITICAL_KELVIN: f64 = 647.1;
        const VAPORIZATION_JOULES_PER_MOLE: f64 = 40_650.0;
        const GAS_CONSTANT_JOULES_PER_MOLE_KELVIN: f64 = 8.314;

        let inverse_kelvin = 1.0 / NORMAL_BOILING_KELVIN
            - (GAS_CONSTANT_JOULES_PER_MOLE_KELVIN * (kilopascals / Self::STANDARD_KILOPASCALS).ln())
                / VAPORIZATION_JOULES_PER_MOLE;

        (1.0 / inverse_kelvin).min(CRITICAL_KELVIN)
    }
}
