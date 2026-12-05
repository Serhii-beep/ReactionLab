use crate::PrecipitatePlan;
use crate::bench_layout::BenchLayout;
use crate::bounding_sphere::BoundingSphere;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::stand_ins::StandIns;

#[derive(Clone, Copy)]
pub(crate) struct CrystalGrowthSources<'a> {
    pub(crate) plan: &'a PrecipitatePlan,
    pub(crate) products: &'a BenchLayout,
    pub(crate) stand_ins: &'a StandIns,
    pub(crate) first_atom: usize,
    pub(crate) first_bond: usize,
    pub(crate) after_bond_count: usize,
    pub(crate) solution: BoundingSphere,
    pub(crate) schedule: DynamicsSchedule,
    pub(crate) random_seed: &'a str,
}
