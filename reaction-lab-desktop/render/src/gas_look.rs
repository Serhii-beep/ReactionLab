use crate::Look;
use crate::luminance::luminance_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GasLook {
    CleanFlame,
    Steam,
    Precipitate,
    SootyFlame,
    IonicSmoke,
}

impl GasLook {
    const BLUE_FLAME: [f64; 3] = [0.0, 0.915, 4.786];
    const NO_FLAME: [f64; 3] = [0.0, 0.0, 0.0];

    pub(crate) fn flame_color(self) -> [f64; 3] {
        match self {
            Self::CleanFlame | Self::SootyFlame => Self::BLUE_FLAME,
            Self::Steam => [0.56, 0.93, 2.98],
            Self::Precipitate | Self::IonicSmoke => Self::NO_FLAME,
        }
    }

    pub(crate) fn flame_luminance(self) -> f64 {
        match self {
            Self::CleanFlame => 0.6,
            Self::Steam => 0.06,
            Self::SootyFlame => 0.35,
            Self::Precipitate | Self::IonicSmoke => 0.0,
        }
    }

    pub(crate) fn particle_keep_per_second(self) -> f64 {
        match self {
            Self::SootyFlame | Self::IonicSmoke => 0.75,
            Self::CleanFlame | Self::Steam | Self::Precipitate => 0.7,
        }
    }

    pub(crate) fn particle_sink_per_density(self) -> f64 {
        if self == Self::Precipitate { 1.2 } else { 0.0 }
    }

    pub(crate) fn flame_light(self) -> [f64; 3] {
        let scale = self.flame_luminance() * Look::LIT_WHITE_LUMINANCE;

        self.flame_color().map(|channel| channel * scale)
    }

    pub(crate) fn emissivity_of(albedo: [f64; 3]) -> f64 {
        1.0 - luminance_of(albedo)
    }
}
