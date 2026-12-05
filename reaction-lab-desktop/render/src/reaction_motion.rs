use std::sync::Arc;

use crate::atom_pairing::pair_atoms;
use crate::bench_bounds::BenchBounds;
use crate::bench_layout::BenchLayout;
use crate::bond_changes::BondChanges;
use crate::camera_cues::CameraCues;
use crate::crystal_growth::CrystalGrowth;
use crate::crystal_growth_sources::CrystalGrowthSources;
use crate::dynamics_recording::DynamicsRecording;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::dynamics_sources::DynamicsSources;
use crate::easing::{ease_in_out_cubic, ease_in_to_glide, progress_within, smooth_progress_between};
use crate::energy_ledger::EnergyLedger;
use crate::gas_run::GasRun;
use crate::gathering::Gathering;
use crate::pairing_refinement::PairingRefinement;
use crate::posed_points::PosedPoints;
use crate::radius_blend::RadiusBlend;
use crate::reaction_simulation::ReactionSimulation;
use crate::reaction_trace::ReactionTrace;
use crate::recorded_bond::RecordedBond;
use crate::recorded_units::RecordedUnits;
use crate::run_bond_sources::RunBondSources;
use crate::run_bonds::RunBonds;
use crate::shown_bench::ShownBench;
use crate::stand_ins::StandIns;
use crate::turn_span::TurnSpan;
use crate::unit_travel::UnitTravel;
use crate::unit_travel_plan::UnitTravelPlan;
use crate::{PhaseSpan, ReactionScript};

pub(crate) struct ReactionMotion {
    pub(crate) bounds: BenchBounds,
    pub(crate) camera_cues: CameraCues,
    pub(crate) trace: ReactionTrace,
    pub(crate) gas_run: Option<GasRun>,
    pub(crate) recording: Arc<DynamicsRecording>,
    script: Arc<ReactionScript>,
    swap_seconds: f64,
    reactants: BenchLayout,
    products: BenchLayout,
    reactant_travels: Vec<UnitTravel>,
    product_travels: Vec<UnitTravel>,
    recorded_reactants: RecordedUnits,
    recorded_products: RecordedUnits,
    run_bonds: RunBonds,
    growth: Option<CrystalGrowth>,
    reactant_stand_ins: (usize, usize),
    product_stand_ins: (usize, usize),
    first_lock: usize,
    landing_lattice_bonds: Vec<usize>,
    shown_bench: ShownBench,
}

impl ReactionMotion {
    const LANDING_BLEND_SECONDS: f64 = 0.3;

    pub(crate) fn new(script: Arc<ReactionScript>, cached_recording: Option<Arc<DynamicsRecording>>) -> Self {
        let before = BenchLayout::of(&script.units_before, script.ambient_kelvin);
        let after = BenchLayout::of(&script.units_after, script.ambient_kelvin);
        let consumed_ids = Self::unit_ids_only_in(&before, &after);
        let produced_ids = Self::unit_ids_only_in(&after, &before);
        let gathering = Gathering::of(&before, &consumed_ids);
        let product_centers = Gathering::slot_centers_around(gathering.meeting, &after, &produced_ids);
        let schedule = DynamicsSchedule::of(&script.phases, script.duration_seconds);
        let bounds = gathering.bounds_with(&before, &after);
        let reactant_travels = UnitTravel::all_of(&before, |unit_id, center| {
            gathering
                .center_of(unit_id)
                .map(|slot| UnitTravelPlan { from_shift: glam::DVec3::ZERO, to_shift: slot - center })
        });
        let product_travels = UnitTravel::all_of(&after, |unit_id, center| {
            let start = Gathering::center_in(&product_centers, unit_id)
                .or_else(|| before.unit_named(unit_id).map(|unit| unit.center))?;

            Some(UnitTravelPlan { from_shift: start - center, to_shift: glam::DVec3::ZERO })
        });
        let gathered = PosedPoints {
            reactants: UnitTravel::positions_at_pose(&reactant_travels, before.atoms.len(), 1.0),
            products: UnitTravel::positions_at_pose(&product_travels, after.atoms.len(), 0.0),
        };
        let reactant_bonds = before.bond_indices_of_units(&consumed_ids);
        let product_bonds = after.bond_indices_of_units(&produced_ids);
        let product_bond_by_ends = BondChanges::index_by_ends(&after.bonds, &product_bonds);
        let nearest_pairs = pair_atoms(
            &before.atom_indices_of_units(&consumed_ids),
            &after.atom_indices_of_units(&produced_ids),
            &before,
            &after,
            &gathered,
        );
        let atom_pairs = PairingRefinement::refined(
            &nearest_pairs,
            &reactant_bonds,
            &before,
            &after,
            &product_bond_by_ends,
            &gathered,
        );
        let reactant_index_by_atom =
            Self::recording_index_by_atom(atom_pairs.iter().map(|pair| pair.reactant), before.atoms.len());
        let product_index_by_atom =
            Self::recording_index_by_atom(atom_pairs.iter().map(|pair| pair.product), after.atoms.len());
        let bond_changes =
            BondChanges::classify(&before.bonds, &reactant_bonds, &product_bonds, &product_bond_by_ends, &atom_pairs);
        let reactant_unit_ids: Vec<String> =
            atom_pairs.iter().map(|pair| before.units[before.atoms[pair.reactant].unit_index].id.clone()).collect();
        let product_unit_ids: Vec<String> =
            atom_pairs.iter().map(|pair| after.units[after.atoms[pair.product].unit_index].id.clone()).collect();
        let ledger = EnergyLedger::new(
            schedule,
            &script.energetics,
            &Self::recording_indices_of(&before, &bond_changes.breaking, &reactant_index_by_atom),
            &Self::recording_indices_of(&after, &bond_changes.forming, &product_index_by_atom),
            &product_unit_ids,
            script.ambient_kelvin,
        );
        let gathered_sphere = gathering.gathered_sphere(&before);
        let recording = cached_recording.unwrap_or_else(|| {
            Arc::new(ReactionSimulation::bake(
                DynamicsSources {
                    script: &script,
                    schedule,
                    atom_pairs: &atom_pairs,
                    before: &before,
                    after: &after,
                    reactant_bonds: &reactant_bonds,
                    product_bonds: &product_bonds,
                    reactant_index_by_atom: &reactant_index_by_atom,
                    product_index_by_atom: &product_index_by_atom,
                    reactant_unit_ids: &reactant_unit_ids,
                    product_unit_ids: &product_unit_ids,
                    gathering: &gathering,
                }
                .input(),
            ))
        });
        let radius_blend = RadiusBlend::of(&atom_pairs, &before, &after, schedule);
        let camera_cues = CameraCues {
            gathered: gathered_sphere,
            final_bounds: after.bounds,
            release_seconds: recording.schedule.release_seconds,
            shown_enthalpy_kilojoules_per_mole: script.energetics.shown_enthalpy().unwrap_or(0.0),
            atom_radii: radius_blend.reactant_radii().to_vec(),
            recording: recording.clone(),
        };
        let trace = ReactionTrace {
            schedule,
            random_seed: script.random_seed.clone(),
            atom_count: atom_pairs.len(),
            reactant_unit_ids: reactant_unit_ids.clone(),
            breaking_bonds: Self::recorded_bonds_of(&before, &bond_changes.breaking, &reactant_index_by_atom),
            forming_bonds: Self::recorded_bonds_of(&after, &bond_changes.forming, &product_index_by_atom),
            meeting: gathering.meeting,
            ambient_kelvin: script.ambient_kelvin,
            radius_blend: Arc::new(radius_blend),
            ledger: Arc::new(ledger),
            recording: recording.clone(),
            rest_places: Arc::new(atom_pairs.iter().map(|pair| after.atoms[pair.product].position).collect()),
            landing: PhaseSpan {
                start: script.duration_seconds - Self::LANDING_BLEND_SECONDS,
                end: script.duration_seconds,
            },
        };
        let gas_run = GasRun::of(&script, &atom_pairs, &after, &trace);
        let swap_seconds = schedule.swap_seconds();
        let recorded_reactants = RecordedUnits::new(
            &before,
            &reactant_index_by_atom,
            &trace,
            TurnSpan { rest_seconds: 0.0, toward_seconds: swap_seconds },
        );
        let recorded_products = RecordedUnits::new(
            &after,
            &product_index_by_atom,
            &trace,
            TurnSpan { rest_seconds: script.duration_seconds, toward_seconds: swap_seconds },
        );
        let reactant_travels: Vec<UnitTravel> = reactant_travels
            .into_iter()
            .filter(|travel| !recorded_reactants.unit_indices.contains(&travel.unit_index))
            .collect();
        let product_travels: Vec<UnitTravel> = product_travels
            .into_iter()
            .filter(|travel| !recorded_products.unit_indices.contains(&travel.unit_index))
            .collect();
        let (run_bonds, previews, echoes) = RunBonds::new(&RunBondSources {
            bond_changes: &bond_changes,
            atom_pairs: &atom_pairs,
            reactant_index_by_atom: &reactant_index_by_atom,
            product_index_by_atom: &product_index_by_atom,
            before: &before,
            after: &after,
        });
        let stand_ins = script.precipitate.as_ref().map_or_else(StandIns::empty, |plan| {
            CrystalGrowth::stand_ins_of(plan, &after, &script.units_after, script.ambient_kelvin)
        });
        let landing_lattice_bonds: Vec<usize> =
            (0..after.lattice_bonds.len()).filter(|&index| after.lattice_bond_touches(index, &produced_ids)).collect();
        let first_lock = after.lattice_bonds.len();
        let reactant_lattice = before.lattice_bonds_away_from(&consumed_ids);
        let reactants = before.staged_with(&previews, &stand_ins, reactant_lattice);
        let products = after.staged_with(&echoes, &stand_ins, after.lattice_bonds.clone());
        let reactant_stand_ins = (before.atoms.len(), before.bonds.len() + previews.len());
        let product_stand_ins = (after.atoms.len(), after.bonds.len() + echoes.len());
        let mut motion = Self {
            bounds,
            camera_cues,
            trace,
            gas_run,
            recording,
            swap_seconds,
            reactants,
            products,
            reactant_travels,
            product_travels,
            recorded_reactants,
            recorded_products,
            run_bonds,
            growth: None,
            reactant_stand_ins,
            product_stand_ins,
            first_lock,
            landing_lattice_bonds,
            script,
            shown_bench: ShownBench::Reactants,
        };

        if let Some(plan) = motion.script.precipitate.clone() {
            let (growth, lock_bonds) = CrystalGrowth::new(&CrystalGrowthSources {
                plan: &plan,
                products: &motion.products,
                stand_ins: &stand_ins,
                first_atom: product_stand_ins.0,
                first_bond: product_stand_ins.1,
                after_bond_count: after.bonds.len(),
                solution: gathered_sphere,
                schedule,
                random_seed: &motion.script.random_seed,
            });

            motion.products.lattice_bonds.extend(lock_bonds);
            motion.growth = Some(growth);
        }

        motion
    }

    pub(crate) fn frame_at(&mut self, seconds: f64) -> &BenchLayout {
        let phases = self.script.phases;
        let duration_seconds = self.script.duration_seconds;

        if seconds < self.swap_seconds {
            if let Some(growth) = &self.growth {
                growth.place(&mut self.reactants, self.reactant_stand_ins.0, self.reactant_stand_ins.1, seconds);
            }

            self.recorded_reactants.place(&mut self.reactants, &self.trace, seconds, 0.0);
            UnitTravel::pose_all(
                &self.reactant_travels,
                &mut self.reactants,
                ease_in_to_glide(progress_within(phases.approach, seconds)),
            );
            self.run_bonds.show_before_swap(&mut self.reactants, &self.recording, seconds);
            self.shown_bench = ShownBench::Reactants;

            return &self.reactants;
        }

        if let Some(growth) = &self.growth {
            growth.place(&mut self.products, self.product_stand_ins.0, self.product_stand_ins.1, seconds);
            growth.lock(&mut self.products, self.first_lock, seconds);
        }

        let landing =
            smooth_progress_between(duration_seconds - Self::LANDING_BLEND_SECONDS, duration_seconds, seconds);

        self.recorded_products.place(&mut self.products, &self.trace, seconds, landing);
        UnitTravel::pose_all(
            &self.product_travels,
            &mut self.products,
            ease_in_out_cubic(progress_within(phases.separation, seconds)),
        );
        self.run_bonds.show_after_swap(&mut self.products, &self.recording, seconds);

        for &index in &self.landing_lattice_bonds {
            self.products.lattice_bonds[index].strength = landing;
        }

        self.shown_bench = ShownBench::Products;

        &self.products
    }

    pub(crate) fn shown(&self) -> &BenchLayout {
        match self.shown_bench {
            ShownBench::Products => &self.products,
            ShownBench::Bench | ShownBench::Reactants => &self.reactants,
        }
    }

    pub(crate) fn shown_bench(&self) -> ShownBench {
        self.shown_bench
    }

    fn unit_ids_only_in(layout: &BenchLayout, other: &BenchLayout) -> Vec<String> {
        layout.units.iter().filter(|unit| other.unit_named(&unit.id).is_none()).map(|unit| unit.id.clone()).collect()
    }

    fn recording_index_by_atom(atoms: impl Iterator<Item = usize>, atom_count: usize) -> Vec<Option<usize>> {
        let mut index_by_atom = vec![None; atom_count];

        for (recording_index, atom) in atoms.enumerate() {
            index_by_atom[atom] = Some(recording_index);
        }

        index_by_atom
    }

    fn recording_indices_of(layout: &BenchLayout, bonds: &[usize], index_by_atom: &[Option<usize>]) -> Vec<usize> {
        let mut indices = Vec::new();

        for &bond in bonds {
            for atom in [layout.bonds[bond].from, layout.bonds[bond].to] {
                if let Some(index) = index_by_atom[atom]
                    && !indices.contains(&index)
                {
                    indices.push(index);
                }
            }
        }

        indices
    }

    fn recorded_bonds_of(layout: &BenchLayout, bonds: &[usize], index_by_atom: &[Option<usize>]) -> Vec<RecordedBond> {
        bonds
            .iter()
            .filter_map(|&bond| {
                Some(RecordedBond {
                    first_atom_index: index_by_atom[layout.bonds[bond].from]?,
                    second_atom_index: index_by_atom[layout.bonds[bond].to]?,
                })
            })
            .collect()
    }
}
