use glam::DVec3;

use crate::activation_shaping::ActivationShaping;
use crate::approach_guides::ApproachGuides;
use crate::bath_cooling::{air_friction_per_second_at, cooling_at};
use crate::bath_setting::BathSetting;
use crate::bonding_picture::BondingPicture;
use crate::dynamics_input::DynamicsInput;
use crate::dynamics_recording::DynamicsRecording;
use crate::interatomic_forces::InteratomicForces;
use crate::landing_guides::LandingGuides;
use crate::langevin_bath::LangevinBath;
use crate::matter::ROOM_TEMPERATURE_KELVIN;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::random_draws::RandomDraws;
use crate::release_budget::ReleaseBudget;

pub(crate) struct ReactionSimulation {
    input: DynamicsInput,
    system: MolecularSystem,
    reactants: Vec<Molecule>,
    products: Vec<Molecule>,
    draws: RandomDraws,
    release_budget: ReleaseBudget,
    interatomic_forces: InteratomicForces,
    approach_guides: ApproachGuides,
    activation_shaping: ActivationShaping,
    landing_guides: LandingGuides,
    bath: LangevinBath,
    ambient_over_room: f64,
    launched: bool,
    rung_down: bool,
}

impl ReactionSimulation {
    const SUBSTEPS_PER_SECOND: f64 = 360.0;
    const SUBSTEPS_PER_FRAME: usize = 3;
    const STEP_SECONDS: f64 = 1.0 / Self::SUBSTEPS_PER_SECOND;
    const STEP_TIME_UNITS: f64 = MolecularSystem::TIME_UNITS_PER_SECOND * Self::STEP_SECONDS;
    const REACTANT_TEMPERATURE_KELVIN: f64 = 1400.0;
    const MOST_AMBIENT_OVER_ROOM: f64 = 2.0;
    const FRICTION_BEFORE_COLLISION_PER_SECOND: f64 = 2.5;
    const FRICTION_REACTING_PER_SECOND: f64 = 0.25;

    pub(crate) fn bake(input: DynamicsInput) -> DynamicsRecording {
        let atom_count = input.atoms.len();
        let schedule = input.schedule;
        let mut simulation = Self::new(input);
        let steps =
            if atom_count > 0 { (schedule.duration_seconds * Self::SUBSTEPS_PER_SECOND).ceil() as usize } else { 0 };
        let mut frames = vec![simulation.snapshot()];

        for step in 0..steps {
            simulation.advance(step as f64 * Self::STEP_SECONDS);

            if (step + 1) % Self::SUBSTEPS_PER_FRAME == 0 {
                frames.push(simulation.snapshot());
            }
        }

        DynamicsRecording {
            frames_per_second: Self::SUBSTEPS_PER_SECOND / Self::SUBSTEPS_PER_FRAME as f64,
            frames,
            schedule,
        }
    }

    fn new(input: DynamicsInput) -> Self {
        let reactant_picture = BondingPicture::of(&input.reactant_bonds, &input.atoms, &input.reactant_rest);
        let product_picture = BondingPicture::of(&input.product_bonds, &input.atoms, &input.product_rest);
        let enthalpy_kilojoules_per_mole = input
            .energetics
            .enthalpy_kilojoules_per_mole
            .unwrap_or_else(|| reactant_picture.dissociation_sum() - product_picture.dissociation_sum());
        let system = MolecularSystem::new(input.atoms.clone(), &input.reactant_rest);
        let reactants = Molecule::all_of(&system.atoms, &input.reactant_unit_ids);
        let products = Molecule::all_of(&system.atoms, &input.product_unit_ids);
        let release_budget = ReleaseBudget::of(&input.energetics, enthalpy_kilojoules_per_mole, system.atoms.len());
        let interatomic_forces = InteratomicForces::new(
            &system,
            reactant_picture.with_anti_bonding(&product_picture),
            product_picture.with_anti_bonding(&reactant_picture),
            &reactants,
            &products,
        );
        let approach_guides = ApproachGuides::new(&system, &reactants, &input.approach_arc_by_unit_id, input.schedule);
        let activation_shaping = ActivationShaping::new(
            &system,
            products.clone(),
            input.product_rest.clone(),
            input.schedule,
            reactant_picture.rebonding_atom_indices(&product_picture),
        );
        let landing_guides = LandingGuides::new(&system, &products, &input.product_rest, input.schedule);
        let bath = LangevinBath::new(&system);
        let ambient_over_room = (input.ambient_kelvin / ROOM_TEMPERATURE_KELVIN).min(Self::MOST_AMBIENT_OVER_ROOM);
        let draws = RandomDraws::new(&input.random_seed);
        let mut simulation = Self {
            input,
            system,
            reactants,
            products,
            draws,
            release_budget,
            interatomic_forces,
            approach_guides,
            activation_shaping,
            landing_guides,
            bath,
            ambient_over_room,
            launched: false,
            rung_down: false,
        };

        simulation.warm();
        simulation.compute_forces(0.0);

        simulation
    }

    fn snapshot(&self) -> Vec<f32> {
        self.system.positions.iter().map(|&value| value as f32).collect()
    }

    fn advance(&mut self, seconds: f64) {
        self.release_when_due(seconds);
        self.kick();
        self.drift();

        let setting = self.bath_setting_at(seconds);
        let keeping: &[Molecule] = if setting.keeps_reactant_drift { &self.reactants } else { &[] };

        self.bath.thermalize(&mut self.system, setting, keeping, Self::STEP_SECONDS, &mut self.draws);
        self.drift();
        self.compute_forces(seconds + Self::STEP_SECONDS);
        self.kick();
    }

    fn release_when_due(&mut self, seconds: f64) {
        let schedule = self.input.schedule;

        if !self.launched && seconds >= schedule.release_seconds {
            self.launched = true;
            self.release_budget.launch_products(
                &mut self.system,
                &self.products,
                &self.input.product_rest,
                &mut self.draws,
            );
        }

        if !self.rung_down && seconds >= schedule.switch_end_seconds {
            self.rung_down = true;
            self.release_budget.ring_down(&mut self.system, &self.products);
        }
    }

    fn bath_setting_at(&self, seconds: f64) -> BathSetting {
        let schedule = &self.input.schedule;

        if !self.launched {
            let friction_per_second = if seconds < schedule.collision_start_seconds {
                Self::FRICTION_BEFORE_COLLISION_PER_SECOND
            } else {
                Self::FRICTION_REACTING_PER_SECOND
            };

            return BathSetting {
                friction_per_second,
                temperature_kelvin: Self::REACTANT_TEMPERATURE_KELVIN * self.ambient_over_room,
                keeps_reactant_drift: true,
            };
        }

        let cooling = cooling_at(schedule, seconds);

        BathSetting {
            friction_per_second: air_friction_per_second_at(schedule, seconds),
            temperature_kelvin: (LangevinBath::BENCH_TEMPERATURE_KELVIN
                + (Self::REACTANT_TEMPERATURE_KELVIN - LangevinBath::BENCH_TEMPERATURE_KELVIN) * (1.0 - cooling))
                * self.ambient_over_room,
            keeps_reactant_drift: false,
        }
    }

    fn compute_forces(&mut self, seconds: f64) {
        let schedule = self.input.schedule;
        let product_weight = schedule.product_weight_at(seconds);

        self.system.forces.fill(0.0);
        self.interatomic_forces.accumulate(
            &mut self.system,
            product_weight,
            schedule.contact_rigidity_at(seconds),
            schedule.anti_bonding_weights_at(seconds),
        );
        self.approach_guides.accumulate(&mut self.system, seconds);
        self.activation_shaping.accumulate(&mut self.system, seconds, product_weight);
        self.landing_guides.accumulate(&mut self.system, seconds, air_friction_per_second_at(&schedule, seconds));
    }

    fn kick(&mut self) {
        let system = &mut self.system;

        for slot in 0..system.velocities.len() {
            system.velocities[slot] +=
                (0.5 * Self::STEP_TIME_UNITS * system.forces[slot]) / system.atoms[slot / 3].mass;
        }
    }

    fn drift(&mut self) {
        let system = &mut self.system;

        for slot in 0..system.positions.len() {
            system.positions[slot] += 0.5 * Self::STEP_TIME_UNITS * system.velocities[slot];
        }
    }

    fn warm(&mut self) {
        for index in 0..self.system.atoms.len() {
            let spread = ((LangevinBath::BOLTZMANN_KILOJOULES_PER_MOLE_KELVIN
                * Self::REACTANT_TEMPERATURE_KELVIN
                * self.ambient_over_room)
                / self.system.atoms[index].mass)
                .sqrt();

            for axis in 0..3 {
                self.system.velocities[index * 3 + axis] = spread * self.draws.standard_normal();
            }
        }

        for molecule in &self.reactants {
            let drift: DVec3 =
                self.system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &self.system.velocities);

            for &index in &molecule.atom_indices {
                self.system.velocities[index * 3] -= drift.x;
                self.system.velocities[index * 3 + 1] -= drift.y;
                self.system.velocities[index * 3 + 2] -= drift.z;
            }
        }
    }
}
