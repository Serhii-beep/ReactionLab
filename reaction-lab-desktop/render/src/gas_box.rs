use glam::DVec3;

use crate::GasLook;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GasBox {
    pub(crate) voxels_per_side: u32,
    pub(crate) origin: DVec3,
    pub(crate) voxel_size: f64,
    pub(crate) look: GasLook,
    pub(crate) particle_albedo: [f64; 3],
    pub(crate) ambient_kelvin: f64,
}

impl GasBox {
    pub(crate) fn emissivity(&self) -> f64 {
        GasLook::emissivity_of(self.particle_albedo)
    }

    pub(crate) fn side_angstrom(&self) -> f64 {
        self.voxel_size * f64::from(self.voxels_per_side)
    }
}
