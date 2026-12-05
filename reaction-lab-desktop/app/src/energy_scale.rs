#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EnergyScale {
    pub(crate) break_energy: Option<f64>,
    pub(crate) break_top: f64,
    highest: f64,
    lowest: f64,
    span: f64,
    plot_top: f64,
    plot_bottom: f64,
}

impl EnergyScale {
    const BREAK_BARRIER_SHARE: f64 = 0.08;
    const BREAK_BARRIERS_BELOW_ZERO: f64 = 1.3;
    const BREAK_TOP_SHARE: f64 = 0.6;
    pub(crate) const BREAK_GAP_PIXELS: f64 = 10.0;

    pub(crate) fn of(enthalpy: f64, activation: Option<f64>, plot_top: f64, plot_bottom: f64) -> Self {
        let highest = 0.0_f64.max(activation.unwrap_or(0.0)).max(enthalpy);
        let lowest = 0.0_f64.min(enthalpy);
        let span = (highest - lowest).max(f64::EPSILON);
        let unbroken =
            Self { break_energy: None, break_top: plot_bottom, highest, lowest, span, plot_top, plot_bottom };

        let Some(activation) = activation else {
            return unbroken;
        };

        if activation <= 0.0 || enthalpy >= 0.0 || activation / span >= Self::BREAK_BARRIER_SHARE {
            return unbroken;
        }

        Self {
            break_energy: Some(-Self::BREAK_BARRIERS_BELOW_ZERO * activation),
            break_top: plot_top + Self::BREAK_TOP_SHARE * (plot_bottom - plot_top),
            ..unbroken
        }
    }

    pub(crate) fn top_of(&self, kilojoules_per_mole: f64) -> f64 {
        let Some(break_energy) = self.break_energy else {
            return self.plot_top
                + ((self.highest - kilojoules_per_mole) / self.span) * (self.plot_bottom - self.plot_top);
        };
        let lower_top = self.break_top + Self::BREAK_GAP_PIXELS;

        if kilojoules_per_mole >= break_energy {
            self.plot_top
                + ((self.highest - kilojoules_per_mole) / (self.highest - break_energy))
                    * (self.break_top - self.plot_top)
        } else {
            lower_top
                + ((break_energy - kilojoules_per_mole) / (break_energy - self.lowest)) * (self.plot_bottom - lower_top)
        }
    }
}
