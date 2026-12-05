use glam::DVec3;

use crate::GasLook;
use crate::gas_obstacle::GasObstacle;
use crate::gas_source::GasSource;
use crate::spark_launch::SparkLaunch;

pub(crate) enum EffectWork {
    GasReveal {
        voxels_per_side: u32,
        origin: DVec3,
        side_angstrom: f64,
        look: GasLook,
        particle_albedo: Option<[f64; 3]>,
        ambient_kelvin: f64,
    },
    GasHide,
    GasClear,
    GasStep {
        step_seconds: f64,
        sources: Vec<GasSource>,
        obstacles: Vec<GasObstacle>,
    },
    GasTakeSnapshot,
    GasRestoreSnapshot(usize),
    GasReleaseSnapshots,
    GasRefresh {
        visible_share: f64,
    },
    SparksLoad {
        launches: Vec<SparkLaunch>,
        ambient_kelvin: f64,
    },
    SparksReset,
    SparksStep {
        seconds: f64,
        step_seconds: f64,
        airflow: bool,
    },
    SparksKeep(f64),
    SparksResume(f64),
    SparksForget,
    SparksShow(u32),
    SparksHide,
}
