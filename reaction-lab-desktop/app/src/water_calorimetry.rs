use reaction_lab_render::ActivationSource;

use crate::energy_profile::EnergyProfile;
use crate::reaction_energetics_of::ReactionEnergeticsOf;
use crate::reaction_summary::ReactionSummary;
use crate::water_reading::WaterReading;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WaterCalorimetry {
    pub(crate) reaction_moles: f64,
    pub(crate) water_milliliters: f64,
    pub(crate) start_celsius: f64,
    pub(crate) end_celsius: f64,
    pub(crate) boiling_celsius: f64,
    pub(crate) profile: EnergyProfile,
}

impl WaterCalorimetry {
    pub(crate) const FREEZING_CELSIUS: f64 = 0.0;
    const REACTION_MOLES: f64 = 0.05;
    const WATER_MILLILITERS: f64 = 100.0;
    const WATER_GRAMS_PER_MILLILITER: f64 = 1.0;
    const WATER_JOULES_PER_GRAM_KELVIN: f64 = 4.184;
    const JOULES_PER_KILOJOULE: f64 = 1000.0;

    pub(crate) fn of(
        reaction: &ReactionSummary,
        profile: EnergyProfile,
        start_celsius: f64,
        boiling_celsius: f64,
    ) -> Option<Self> {
        let energetics = ReactionEnergeticsOf::reaction(reaction);

        if !energetics.in_water || energetics.activation_source != ActivationSource::Heat {
            return None;
        }

        let released_joules = -profile.enthalpy_kilojoules_per_mole * Self::REACTION_MOLES * Self::JOULES_PER_KILOJOULE;
        let water_joules_per_kelvin =
            Self::WATER_MILLILITERS * Self::WATER_GRAMS_PER_MILLILITER * Self::WATER_JOULES_PER_GRAM_KELVIN;

        Some(Self {
            reaction_moles: Self::REACTION_MOLES,
            water_milliliters: Self::WATER_MILLILITERS,
            start_celsius,
            end_celsius: start_celsius + released_joules / water_joules_per_kelvin,
            boiling_celsius,
            profile,
        })
    }

    pub(crate) fn reading_at(&self, seconds: f64) -> WaterReading {
        let celsius =
            self.start_celsius + (self.end_celsius - self.start_celsius) * self.profile.enthalpy_share_at(seconds);

        WaterReading {
            celsius: celsius.clamp(Self::FREEZING_CELSIUS, self.boiling_celsius.max(Self::FREEZING_CELSIUS)),
            boiling: celsius >= self.boiling_celsius,
            freezing: celsius < Self::FREEZING_CELSIUS,
        }
    }
}
