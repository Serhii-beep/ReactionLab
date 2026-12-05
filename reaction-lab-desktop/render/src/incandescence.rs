use std::sync::OnceLock;

use crate::Look;
use crate::blackbody::Blackbody;
use crate::matter::FLAME_CEILING_KELVIN;

pub(crate) struct Incandescence {
    table: Vec<Blackbody>,
    draper_point_log_luminance: f64,
    bright_as_lit_white_log_luminance: f64,
}

impl Incandescence {
    pub(crate) const DRAPER_POINT_KELVIN: f64 = 798.0;
    const BRIGHT_AS_LIT_WHITE_KELVIN: f64 = 1200.0;
    const TABLE_STEP_KELVIN: f64 = 25.0;

    pub(crate) fn get() -> &'static Self {
        static INCANDESCENCE: OnceLock<Incandescence> = OnceLock::new();

        INCANDESCENCE.get_or_init(|| {
            let steps =
                ((FLAME_CEILING_KELVIN - Self::DRAPER_POINT_KELVIN) / Self::TABLE_STEP_KELVIN).ceil() as usize + 1;

            Self {
                table: (0..steps)
                    .map(|step| Blackbody::at(Self::DRAPER_POINT_KELVIN + step as f64 * Self::TABLE_STEP_KELVIN))
                    .collect(),
                draper_point_log_luminance: Blackbody::at(Self::DRAPER_POINT_KELVIN).log_luminance,
                bright_as_lit_white_log_luminance: Blackbody::at(Self::BRIGHT_AS_LIT_WHITE_KELVIN).log_luminance,
            }
        })
    }

    pub(crate) fn color_of(&self, temperature_kelvin: f64, emissivity: f64) -> [f64; 3] {
        let luminance = self.luminance_of(temperature_kelvin, emissivity);

        self.chromaticity_of(temperature_kelvin).map(|channel| channel * luminance)
    }

    pub(crate) fn luminance_of(&self, temperature_kelvin: f64, emissivity: f64) -> f64 {
        if temperature_kelvin <= Self::DRAPER_POINT_KELVIN {
            return 0.0;
        }

        let log_luminance = self.log_luminance_at(temperature_kelvin) + emissivity.ln();
        let true_ratio = (log_luminance - self.bright_as_lit_white_log_luminance).exp();
        let log_ratio = (log_luminance - self.draper_point_log_luminance)
            / (self.bright_as_lit_white_log_luminance - self.draper_point_log_luminance);

        Look::LIT_WHITE_LUMINANCE * true_ratio.min(log_ratio).max(0.0)
    }

    fn chromaticity_of(&self, temperature_kelvin: f64) -> [f64; 3] {
        let step = self.step_at(temperature_kelvin);
        let lower = self.table[step.floor() as usize].color;
        let upper = self.table[step.ceil() as usize].color;
        let amount = step - step.floor();

        [0, 1, 2].map(|channel| lower[channel] + (upper[channel] - lower[channel]) * amount)
    }

    fn log_luminance_at(&self, temperature_kelvin: f64) -> f64 {
        let step = self.step_at(temperature_kelvin);
        let lower = self.table[step.floor() as usize].log_luminance;
        let upper = self.table[step.ceil() as usize].log_luminance;

        lower + (upper - lower) * (step - step.floor())
    }

    fn step_at(&self, temperature_kelvin: f64) -> f64 {
        ((temperature_kelvin - Self::DRAPER_POINT_KELVIN) / Self::TABLE_STEP_KELVIN)
            .max(0.0)
            .min((self.table.len() - 1) as f64)
    }
}
