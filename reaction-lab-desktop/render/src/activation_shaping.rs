use std::collections::HashSet;

use glam::{DQuat, DVec3};

use crate::best_fit_rotation::BestFitRotation;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::{ease_in_out_cubic, progress_between, smooth_progress_between};
use crate::first_contact::FirstContact;
use crate::formed_arrangement::formed_arrangement_of;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::spring_pull::SpringPull;
use crate::three_math::{lerped, rotated};

pub(crate) struct ActivationShaping {
    cluster_atom_indices: Vec<usize>,
    cluster_mass: f64,
    products: Vec<Molecule>,
    product_rest: Vec<f64>,
    schedule: DynamicsSchedule,
    rebonding_atom_indices: HashSet<usize>,
    first_contact: Option<FirstContact>,
}

impl ActivationShaping {
    const SHAPE_RATE: f64 = 7.0;
    const SHAPE_DAMPING: f64 = 1.0;
    const SHAPE_MIN_PULLED_MASS: f64 = 4.0;
    const HOLD_RATE: f64 = 3.0;
    const CRITICAL_DAMPING: f64 = 2.0;

    pub(crate) fn new(
        system: &MolecularSystem,
        products: Vec<Molecule>,
        product_rest: Vec<f64>,
        schedule: DynamicsSchedule,
        rebonding_atom_indices: HashSet<usize>,
    ) -> Self {
        Self {
            cluster_atom_indices: (0..system.atoms.len()).collect(),
            cluster_mass: system.atoms.iter().fold(0.0, |sum, atom| sum + atom.mass),
            products,
            product_rest,
            schedule,
            rebonding_atom_indices,
            first_contact: None,
        }
    }

    pub(crate) fn accumulate(&mut self, system: &mut MolecularSystem, seconds: f64, product_weight: f64) {
        let schedule = &self.schedule;
        let weight =
            smooth_progress_between(schedule.collision_start_seconds, schedule.bonds_break_start_seconds, seconds)
                * (1.0 - product_weight);

        if weight <= 0.0 {
            return;
        }

        let cluster_center =
            system.mass_weighted_mean_of(&self.cluster_atom_indices, self.cluster_mass, &system.positions);
        let cluster_drift =
            system.mass_weighted_mean_of(&self.cluster_atom_indices, self.cluster_mass, &system.velocities);
        let current_shape: Vec<DVec3> =
            (0..system.atoms.len()).map(|index| system.offset_of(index, cluster_center)).collect();

        if self.first_contact.is_none() {
            self.first_contact = Some(FirstContact {
                start_shape: current_shape.clone(),
                formed_shape: formed_arrangement_of(&current_shape, &self.products, &self.product_rest, &system.atoms),
                hold_point: cluster_center,
            });
        }

        let Some(first_contact) = &self.first_contact else {
            return;
        };
        let progress = ease_in_out_cubic(progress_between(
            schedule.collision_start_seconds,
            schedule.switch_start_seconds,
            seconds,
        ));
        let desired_shape: Vec<DVec3> = first_contact
            .start_shape
            .iter()
            .zip(&first_contact.formed_shape)
            .map(|(&start, &formed)| lerped(start, formed, progress))
            .collect();
        let cluster_turn = BestFitRotation::between(&desired_shape, &current_shape);
        let hold_point = first_contact.hold_point;

        self.pull_into_shape(system, &desired_shape, cluster_turn, cluster_center, cluster_drift, weight);
        self.hold_in_place(system, hold_point, cluster_center, cluster_drift, weight);
    }

    fn pull_into_shape(
        &self,
        system: &mut MolecularSystem,
        desired_shape: &[DVec3],
        cluster_turn: DQuat,
        cluster_center: DVec3,
        cluster_drift: DVec3,
        weight: f64,
    ) {
        let spring = SpringPull {
            omega: Self::SHAPE_RATE / MolecularSystem::TIME_UNITS_PER_SECOND,
            damping: Self::SHAPE_DAMPING,
            weight,
            drift: cluster_drift,
            min_pulled_mass: 0.0,
        };
        let rebonding_spring = SpringPull { min_pulled_mass: Self::SHAPE_MIN_PULLED_MASS, ..spring };
        let force_before_pull = system.total_force();

        for (index, &offset) in desired_shape.iter().enumerate() {
            let goal_position = rotated(offset, cluster_turn) + cluster_center;
            let chosen = if self.rebonding_atom_indices.contains(&index) { &rebonding_spring } else { &spring };

            system.pull_toward(index, goal_position, chosen);
        }

        let counter_acceleration = (system.total_force() - force_before_pull) * (-1.0 / self.cluster_mass);

        system.accelerate(&self.cluster_atom_indices, counter_acceleration, 1.0);
    }

    fn hold_in_place(
        &self,
        system: &mut MolecularSystem,
        hold_point: DVec3,
        cluster_center: DVec3,
        cluster_drift: DVec3,
        weight: f64,
    ) {
        let omega = Self::HOLD_RATE / MolecularSystem::TIME_UNITS_PER_SECOND;
        let mut acceleration = (hold_point - cluster_center) * (omega * omega);
        let drift_scale = -Self::CRITICAL_DAMPING * omega;

        acceleration.x += cluster_drift.x * drift_scale;
        acceleration.y += cluster_drift.y * drift_scale;
        acceleration.z += cluster_drift.z * drift_scale;
        system.accelerate(&self.cluster_atom_indices, acceleration, weight);
    }
}
