use crate::atom_pair::AtomPair;
use crate::bench_layout::BenchLayout;
use crate::dynamics_schedule::DynamicsSchedule;

#[derive(Clone, Debug)]
pub(crate) struct RadiusBlend {
    reactant_radii: Vec<f64>,
    product_radii: Vec<f64>,
    schedule: DynamicsSchedule,
}

impl RadiusBlend {
    pub(crate) fn of(
        atom_pairs: &[AtomPair],
        before: &BenchLayout,
        after: &BenchLayout,
        schedule: DynamicsSchedule,
    ) -> Self {
        Self {
            reactant_radii: atom_pairs.iter().map(|pair| before.atoms[pair.reactant].radius).collect(),
            product_radii: atom_pairs.iter().map(|pair| after.atoms[pair.product].radius).collect(),
            schedule,
        }
    }

    pub(crate) fn radius_at(&self, atom_index: usize, seconds: f64) -> f64 {
        self.reactant_radii[atom_index]
            + (self.product_radii[atom_index] - self.reactant_radii[atom_index])
                * self.schedule.product_weight_at(seconds)
    }

    pub(crate) fn reactant_radii(&self) -> &[f64] {
        &self.reactant_radii
    }
}
