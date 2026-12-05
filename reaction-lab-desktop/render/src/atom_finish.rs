use crate::Phase;

pub(crate) struct AtomFinish {
    pub(crate) roughness: f64,
    pub(crate) clearcoat: f64,
    pub(crate) emissive: f64,
}

impl AtomFinish {
    pub(crate) fn of(phase: Phase) -> Self {
        match phase {
            Phase::Solid => Self { roughness: 0.35, clearcoat: 0.15, emissive: 0.0 },
            Phase::Liquid => Self { roughness: 0.2, clearcoat: 0.4, emissive: 0.0 },
            Phase::Gas => Self { roughness: 0.3, clearcoat: 0.0, emissive: 0.0 },
            Phase::Aqueous => Self { roughness: 0.25, clearcoat: 0.3, emissive: 0.0 },
            Phase::Plasma => Self { roughness: 0.5, clearcoat: 0.0, emissive: 0.6 },
        }
    }
}
