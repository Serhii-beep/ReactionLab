use std::collections::HashMap;

use crate::approach_arc::ApproachArc;
use crate::approach_path::ApproachPath;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::{ease_in_to_glide, glide_rate_of, progress_between};
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;

pub(crate) struct ApproachGuides {
    paths: Vec<ApproachPath>,
    schedule: DynamicsSchedule,
}

impl ApproachGuides {
    const APPROACH_RATE: f64 = 9.0;

    pub(crate) fn new(
        system: &MolecularSystem,
        molecules: &[Molecule],
        arc_by_unit_id: &HashMap<String, ApproachArc>,
        schedule: DynamicsSchedule,
    ) -> Self {
        let paths = molecules
            .iter()
            .filter_map(|molecule| {
                let arc = *arc_by_unit_id.get(&molecule.unit_id)?;
                let center = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.positions);

                Some(ApproachPath { molecule: molecule.clone(), arc, center_offset: center - arc.from })
            })
            .collect();

        Self { paths, schedule }
    }

    pub(crate) fn accumulate(&self, system: &mut MolecularSystem, seconds: f64) {
        let weight = self.schedule.approach_weight_at(seconds);

        if weight <= 0.0 {
            return;
        }

        let approach_end_seconds = self.schedule.approach_end_seconds;
        let progress = progress_between(0.0, approach_end_seconds, seconds);
        let travel = ease_in_to_glide(progress);
        let travel_rate = if progress < 1.0 {
            glide_rate_of(progress) / (approach_end_seconds * MolecularSystem::TIME_UNITS_PER_SECOND)
        } else {
            0.0
        };
        let omega = Self::APPROACH_RATE / MolecularSystem::TIME_UNITS_PER_SECOND;

        for path in &self.paths {
            let molecule = &path.molecule;
            let center = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.positions);
            let drift = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.velocities);
            let goal_position = path.arc.point_at(travel) + path.center_offset;
            let goal_velocity = path.arc.slope_at(travel) * travel_rate - drift;
            let mut acceleration = (goal_position - center) * (omega * omega);

            acceleration.x += goal_velocity.x * (2.0 * omega);
            acceleration.y += goal_velocity.y * (2.0 * omega);
            acceleration.z += goal_velocity.z * (2.0 * omega);
            system.accelerate(&molecule.atom_indices, acceleration, weight);
        }
    }
}
