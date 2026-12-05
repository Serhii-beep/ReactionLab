use crate::{GasLook, ParticlePlan};

#[derive(Clone, Debug, PartialEq)]
pub struct GasPlan {
    pub look: GasLook,
    pub particles: Option<ParticlePlan>,
}
