use std::f64::consts::PI;

use glam::{DQuat, DVec3};

use crate::bench_layout::BenchLayout;
use crate::best_fit_rotation::BestFitRotation;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::{ease_in_out_cubic, ease_in_out_cubic_rate_of, progress_between, smooth_progress_between};
use crate::landing_product::LandingProduct;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::pose_timing::PoseTiming;
use crate::spring_pull::SpringPull;
use crate::three_math::{length_of, lerped, rotated, slerped};

pub(crate) struct LandingGuides {
    products: Vec<LandingProduct>,
    schedule: DynamicsSchedule,
}

impl LandingGuides {
    const SETTLE_START_SECONDS: f64 = 0.0;
    const SETTLE_FULL_SECONDS: f64 = 0.85;
    const SETTLE_RATE: f64 = 4.0;
    const POSE_START_SECONDS: f64 = 0.7;
    const POSE_FULL_SECONDS: f64 = 1.4;
    const POSE_TURN_SECONDS: f64 = 1.0;
    const POSE_RATE: f64 = 9.0;
    const CRITICAL_DAMPING: f64 = 2.0;
    const FULL_HOP_TURN_RADIANS: f64 = PI / 2.0;

    pub(crate) fn new(
        system: &MolecularSystem,
        molecules: &[Molecule],
        product_rest: &[f64],
        schedule: DynamicsSchedule,
    ) -> Self {
        Self {
            products: molecules
                .iter()
                .map(|molecule| Self::landing_product_of(molecule, system, product_rest))
                .collect(),
            schedule,
        }
    }

    pub(crate) fn accumulate(&self, system: &mut MolecularSystem, seconds: f64, air_friction_per_second: f64) {
        let since_release = seconds - self.schedule.release_seconds;
        let settle_weight =
            smooth_progress_between(Self::SETTLE_START_SECONDS, Self::SETTLE_FULL_SECONDS, since_release);

        if settle_weight <= 0.0 {
            return;
        }

        let timing = Self::pose_timing_at(since_release);
        let settle_friction = Self::settle_friction_of(settle_weight, air_friction_per_second);

        for product in &self.products {
            let turning = timing.weight > 0.0 && timing.turn < 1.0;
            let (center, drift, current_turn) = Self::measure(system, product, turning);
            let landing_spot = DVec3::new(
                product.rest_center.x,
                product.rest_center.y + product.hop_height * Self::hop_share_of(current_turn) * timing.hop,
                product.rest_center.z,
            );

            Self::settle(system, product, center, drift, landing_spot, settle_weight, settle_friction);

            if timing.weight > 0.0 {
                Self::pose(system, product, &timing, center, drift, current_turn, landing_spot);
            }
        }
    }

    fn measure(system: &MolecularSystem, product: &LandingProduct, turning: bool) -> (DVec3, DVec3, DQuat) {
        let molecule = &product.molecule;
        let center = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.positions);
        let drift = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.velocities);

        if !turning || molecule.atom_indices.len() <= 1 {
            return (center, drift, DQuat::IDENTITY);
        }

        let current_shape: Vec<DVec3> =
            molecule.atom_indices.iter().map(|&index| system.offset_of(index, center)).collect();

        (center, drift, BestFitRotation::between(&product.rest_shape, &current_shape))
    }

    fn settle(
        system: &mut MolecularSystem,
        product: &LandingProduct,
        center: DVec3,
        drift: DVec3,
        landing_spot: DVec3,
        weight: f64,
        friction: f64,
    ) {
        let omega = Self::SETTLE_RATE / MolecularSystem::TIME_UNITS_PER_SECOND;
        let mut acceleration = (landing_spot - center) * (weight * omega * omega);

        acceleration.x += drift.x * -friction;
        acceleration.y += drift.y * -friction;
        acceleration.z += drift.z * -friction;
        system.accelerate(&product.molecule.atom_indices, acceleration, 1.0);
    }

    fn pose(
        system: &mut MolecularSystem,
        product: &LandingProduct,
        timing: &PoseTiming,
        center: DVec3,
        drift: DVec3,
        current_turn: DQuat,
        landing_spot: DVec3,
    ) {
        let pose_turn = slerped(current_turn, DQuat::IDENTITY, timing.turn);
        let pose_anchor = lerped(center, landing_spot, timing.turn);
        let homeward = landing_spot - center;
        let mut anchor_velocity = drift * (1.0 - timing.turn);

        anchor_velocity.x += homeward.x * timing.turn_rate;
        anchor_velocity.y += homeward.y * timing.turn_rate;
        anchor_velocity.z += homeward.z * timing.turn_rate;

        let spring = SpringPull {
            omega: Self::POSE_RATE / MolecularSystem::TIME_UNITS_PER_SECOND,
            damping: Self::CRITICAL_DAMPING,
            weight: timing.weight,
            drift: anchor_velocity,
            min_pulled_mass: 0.0,
        };

        for (position, &index) in product.molecule.atom_indices.iter().enumerate() {
            let goal_position = rotated(product.rest_shape[position], pose_turn) + pose_anchor;

            system.pull_toward(index, goal_position, &spring);
        }
    }

    fn settle_friction_of(weight: f64, air_friction_per_second: f64) -> f64 {
        let omega = Self::SETTLE_RATE / MolecularSystem::TIME_UNITS_PER_SECOND;

        (Self::CRITICAL_DAMPING * weight.sqrt() * omega
            - air_friction_per_second / MolecularSystem::TIME_UNITS_PER_SECOND)
            .max(0.0)
    }

    fn pose_timing_at(since_release: f64) -> PoseTiming {
        let turn_progress = progress_between(
            Self::POSE_START_SECONDS,
            Self::POSE_START_SECONDS + Self::POSE_TURN_SECONDS,
            since_release,
        );

        PoseTiming {
            weight: smooth_progress_between(Self::POSE_START_SECONDS, Self::POSE_FULL_SECONDS, since_release),
            turn: ease_in_out_cubic(turn_progress),
            turn_rate: if turn_progress < 1.0 {
                ease_in_out_cubic_rate_of(turn_progress)
                    / (Self::POSE_TURN_SECONDS * MolecularSystem::TIME_UNITS_PER_SECOND)
            } else {
                0.0
            },
            hop: (PI * turn_progress).sin(),
        }
    }

    fn hop_share_of(turn: DQuat) -> f64 {
        let angle = 2.0 * turn.w.abs().min(1.0).acos();

        (angle / Self::FULL_HOP_TURN_RADIANS).min(1.0)
    }

    fn landing_product_of(molecule: &Molecule, system: &MolecularSystem, product_rest: &[f64]) -> LandingProduct {
        let rest_center = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, product_rest);
        let rest_shape: Vec<DVec3> = molecule
            .atom_indices
            .iter()
            .map(|&index| {
                DVec3::new(product_rest[index * 3], product_rest[index * 3 + 1], product_rest[index * 3 + 2])
                    - rest_center
            })
            .collect();
        let reach =
            molecule.atom_indices.iter().zip(&rest_shape).fold(0.0, |farthest: f64, (&index, offset)| {
                farthest.max(length_of(*offset) + system.atoms[index].radius)
            });

        LandingProduct {
            molecule: molecule.clone(),
            rest_center,
            rest_shape,
            hop_height: (reach + BenchLayout::FLOOR_CLEARANCE - rest_center.y).max(0.0),
        }
    }
}
