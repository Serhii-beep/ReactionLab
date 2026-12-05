use std::f64::consts::PI;

use glam::DVec3;

use crate::bench_layout::BenchLayout;
use crate::carried_bond::CarriedBond;
use crate::crystal_growth_sources::CrystalGrowthSources;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::{ease_in_out_cubic, progress_between, smooth_progress_between};
use crate::lattice_contacts::lattice_contacts_among;
use crate::lattice_lock::LatticeLock;
use crate::placed_atom::PlacedAtom;
use crate::placed_bond::PlacedBond;
use crate::placed_unit::PlacedUnit;
use crate::random_draws::RandomDraws;
use crate::stand_in_flight::StandInFlight;
use crate::stand_ins::StandIns;
use crate::three_math::{distance_between, lerped, normalized, scaled_down};
use crate::unit_extent::UnitExtent;
use crate::{LayoutUnit, PrecipitatePlan};

pub(crate) struct CrystalGrowth {
    flights: Vec<StandInFlight>,
    locks: Vec<LatticeLock>,
    schedule: DynamicsSchedule,
}

impl CrystalGrowth {
    const FLIGHT_SECONDS: f64 = 0.7;
    const APPEAR_SECONDS: f64 = 0.3;
    const APPEAR_START_AFTER_RELEASE: f64 = -0.05;
    const APPEAR_END_AFTER_RELEASE: f64 = 0.45;
    const FIRST_ARRIVAL_AFTER_RELEASE_SECONDS: f64 = 0.7;
    const LAST_ARRIVAL_BEFORE_END_SECONDS: f64 = 0.1;
    const LOCK_SECONDS: f64 = 0.15;
    const LANDING_SECONDS: f64 = 0.3;
    const SOLUTION_REACH_MINIMUM: f64 = 0.3;
    const SOLUTION_REACH_MAXIMUM: f64 = 0.8;
    const LOWEST_START_ANGSTROM: f64 = 0.6;
    const ARC_LIFT_SHARE: f64 = 0.35;
    const BOB_ANGSTROM: f64 = 0.08;
    const BOB_RADIANS_PER_SECOND: f64 = 3.7;

    pub(crate) fn stand_ins_of(
        plan: &PrecipitatePlan,
        after: &BenchLayout,
        units_after: &[LayoutUnit],
        ambient_kelvin: f64,
    ) -> StandIns {
        let offset = Self::lattice_offset_of(plan, after, units_after);
        let mut stand_ins = StandIns::empty();

        for unit in &plan.stand_ins {
            let unit_index = stand_ins.units.len();
            let first_atom = stand_ins.atoms.len();
            let atoms: Vec<PlacedAtom> = unit
                .atoms
                .iter()
                .map(|atom| PlacedAtom {
                    symbol: atom.symbol.clone(),
                    phase: atom.phase,
                    color: atom.color,
                    radius: atom.radius,
                    position: atom.position + offset,
                    ion: atom.ion,
                    unit_index,
                    temperature_kelvin: ambient_kelvin,
                })
                .collect();
            let rest_center = Self::centroid_of(atoms.iter().map(|atom| atom.position), atoms.len());

            stand_ins.units.push(PlacedUnit {
                id: unit.id.clone(),
                substance_id: unit.substance_id.clone(),
                center: rest_center,
                radius: UnitExtent::of(unit.atoms.iter()).radius,
            });

            for bond in &unit.bonds {
                stand_ins.bonds.push(PlacedBond {
                    from: first_atom + bond.from,
                    to: first_atom + bond.to,
                    kind: bond.kind,
                    side_point: rest_center,
                    strength: 0.0,
                    partial: false,
                });
            }

            stand_ins.atoms.extend(atoms);
        }

        stand_ins
    }

    pub(crate) fn new(sources: &CrystalGrowthSources) -> (Self, Vec<PlacedBond>) {
        let products = sources.products;
        let real_atoms: Vec<usize> = (0..sources.first_atom)
            .filter(|&index| products.units[products.atoms[index].unit_index].substance_id == sources.plan.substance_id)
            .collect();
        let nucleus =
            Self::centroid_of(real_atoms.iter().map(|&index| products.atoms[index].position), real_atoms.len());
        let flights = Self::flights_of(sources, nucleus);
        let (locks, lock_bonds) = Self::lattice_locks_of(&flights, sources, &real_atoms);

        (Self { flights, locks, schedule: sources.schedule }, lock_bonds)
    }

    pub(crate) fn place(&self, layout: &mut BenchLayout, first_atom: usize, first_bond: usize, seconds: f64) {
        for flight in &self.flights {
            let appear =
                smooth_progress_between(flight.appear_seconds, flight.appear_seconds + Self::APPEAR_SECONDS, seconds);
            let progress = ease_in_out_cubic(progress_between(
                flight.arrival_seconds - Self::FLIGHT_SECONDS,
                flight.arrival_seconds,
                seconds,
            ));
            let mut center = Self::quadratic_point_of(flight.start, flight.control, flight.rest_center, progress);

            center.y += Self::BOB_ANGSTROM
                * (seconds * Self::BOB_RADIANS_PER_SECOND + flight.bob_phase).sin()
                * (1.0 - progress);

            for (position, &atom) in flight.atoms.iter().enumerate() {
                let placed = &mut layout.atoms[first_atom + atom];

                placed.position = (flight.rests[position] - flight.rest_center) + center;
                placed.radius = flight.rest_radii[position] * appear;
            }

            for carried in &flight.bonds {
                let bond = &mut layout.bonds[first_bond + carried.bond];

                bond.side_point = (carried.rest_side - flight.rest_center) + center;
                bond.strength = appear;
            }
        }
    }

    pub(crate) fn lock(&self, layout: &mut BenchLayout, first_lock: usize, seconds: f64) {
        for lock in &self.locks {
            let strength = lock
                .flight_indices
                .iter()
                .map(|flight_index| self.lock_at(*flight_index, seconds))
                .fold(f64::INFINITY, f64::min);

            layout.lattice_bonds[first_lock + lock.bond].strength = strength;
        }
    }

    fn lock_at(&self, flight_index: Option<usize>, seconds: f64) -> f64 {
        match flight_index {
            None => smooth_progress_between(
                self.schedule.duration_seconds - Self::LANDING_SECONDS,
                self.schedule.duration_seconds,
                seconds,
            ),
            Some(index) => {
                let arrival_seconds = self.flights[index].arrival_seconds;

                smooth_progress_between(arrival_seconds, arrival_seconds + Self::LOCK_SECONDS, seconds)
            }
        }
    }

    fn flights_of(sources: &CrystalGrowthSources, nucleus: DVec3) -> Vec<StandInFlight> {
        let CrystalGrowthSources {
            products, stand_ins, first_atom, first_bond, solution, schedule, random_seed, ..
        } = *sources;
        let mut draws = RandomDraws::new(&format!("{random_seed}:stand-ins"));
        let unit_count = stand_ins.units.len();
        let rest_centers: Vec<DVec3> = (0..unit_count)
            .map(|unit| {
                let atoms: Vec<DVec3> = (0..stand_ins.atoms.len())
                    .filter(|&atom| stand_ins.atoms[atom].unit_index == unit)
                    .map(|atom| products.atoms[first_atom + atom].position)
                    .collect();

                Self::centroid_of(atoms.iter().copied(), atoms.len())
            })
            .collect();
        let ranks = Self::rank_by_distance(
            &rest_centers.iter().map(|&center| distance_between(center, nucleus)).collect::<Vec<_>>(),
        );
        let first_arrival = schedule.release_seconds + Self::FIRST_ARRIVAL_AFTER_RELEASE_SECONDS;
        let last_arrival = (schedule.duration_seconds - Self::LAST_ARRIVAL_BEFORE_END_SECONDS).max(first_arrival);

        (0..unit_count)
            .map(|unit| {
                let atoms: Vec<usize> =
                    (0..stand_ins.atoms.len()).filter(|&atom| stand_ins.atoms[atom].unit_index == unit).collect();
                let bonds: Vec<CarriedBond> = (0..stand_ins.bonds.len())
                    .filter(|&bond| stand_ins.atoms[stand_ins.bonds[bond].from].unit_index == unit)
                    .map(|bond| CarriedBond { bond, rest_side: products.bonds[first_bond + bond].side_point })
                    .collect();
                let rest_center = rest_centers[unit];
                let x = draws.standard_normal();
                let y = draws.standard_normal();
                let z = draws.standard_normal();
                let direction = normalized(DVec3::new(x, y, z));
                let reach = solution.radius
                    * (Self::SOLUTION_REACH_MINIMUM
                        + (Self::SOLUTION_REACH_MAXIMUM - Self::SOLUTION_REACH_MINIMUM) * draws.uniform());
                let mut start = solution.center + direction * reach;

                start.y = start.y.max(Self::LOWEST_START_ANGSTROM);

                let mut control = lerped(start, rest_center, 0.5);

                control.y += distance_between(start, rest_center) * Self::ARC_LIFT_SHARE;

                let appear_seconds = schedule.release_seconds
                    + Self::APPEAR_START_AFTER_RELEASE
                    + (Self::APPEAR_END_AFTER_RELEASE - Self::APPEAR_START_AFTER_RELEASE) * draws.uniform();
                let arrival_seconds = first_arrival
                    + (last_arrival - first_arrival) * (ranks[unit] as f64 / (unit_count.max(2) - 1) as f64);
                let bob_phase = draws.uniform() * PI * 2.0;

                StandInFlight {
                    rests: atoms.iter().map(|&atom| products.atoms[first_atom + atom].position).collect(),
                    rest_radii: atoms.iter().map(|&atom| stand_ins.atoms[atom].radius).collect(),
                    atoms,
                    bonds,
                    rest_center,
                    start,
                    control,
                    appear_seconds,
                    arrival_seconds,
                    bob_phase,
                }
            })
            .collect()
    }

    fn lattice_locks_of(
        flights: &[StandInFlight],
        sources: &CrystalGrowthSources,
        real_atoms: &[usize],
    ) -> (Vec<LatticeLock>, Vec<PlacedBond>) {
        let CrystalGrowthSources { products, stand_ins, first_atom, first_bond, after_bond_count, .. } = *sources;
        let flight_of_atom = |atom: usize| {
            (atom >= first_atom)
                .then(|| flights.iter().position(|flight| flight.atoms.contains(&(atom - first_atom))))
                .flatten()
        };
        let members: Vec<usize> =
            real_atoms.iter().copied().chain(first_atom..first_atom + stand_ins.atoms.len()).collect();
        let bonds: Vec<&PlacedBond> = products
            .bonds
            .iter()
            .take(after_bond_count)
            .filter(|bond| real_atoms.contains(&bond.from))
            .chain(products.bonds[first_bond..first_bond + stand_ins.bonds.len()].iter())
            .collect();
        let mut locks = Vec::new();
        let mut lock_bonds = Vec::new();

        for contact in lattice_contacts_among(&products.atoms, &members, &bonds) {
            let flight_indices = [flight_of_atom(contact.from), flight_of_atom(contact.to)];

            if flight_indices.iter().any(Option::is_some) {
                locks.push(LatticeLock { bond: lock_bonds.len(), flight_indices });
                lock_bonds.push(contact);
            }
        }

        (locks, lock_bonds)
    }

    fn lattice_offset_of(plan: &PrecipitatePlan, after: &BenchLayout, units_after: &[LayoutUnit]) -> DVec3 {
        let Some(unit) = units_after.iter().find(|candidate| candidate.substance_id == plan.substance_id) else {
            return DVec3::ZERO;
        };
        let placed = after.atoms.iter().find(|atom| after.units[atom.unit_index].id == unit.id);

        match (placed, unit.atoms.first()) {
            (Some(placed), Some(first)) => placed.position - first.position,
            _ => DVec3::ZERO,
        }
    }

    fn rank_by_distance(distances: &[f64]) -> Vec<usize> {
        let mut order: Vec<usize> = (0..distances.len()).collect();
        let mut ranks = vec![0; distances.len()];

        order.sort_by(|&first, &second| distances[first].total_cmp(&distances[second]));

        for (rank, index) in order.into_iter().enumerate() {
            ranks[index] = rank;
        }

        ranks
    }

    fn quadratic_point_of(start: DVec3, control: DVec3, end: DVec3, progress: f64) -> DVec3 {
        let rest = 1.0 - progress;
        let mut target = start * (rest * rest);
        let control_weight = 2.0 * rest * progress;
        let end_weight = progress * progress;

        target.x += control.x * control_weight;
        target.y += control.y * control_weight;
        target.z += control.z * control_weight;
        target.x += end.x * end_weight;
        target.y += end.y * end_weight;
        target.z += end.z * end_weight;

        target
    }

    fn centroid_of(points: impl Iterator<Item = DVec3>, count: usize) -> DVec3 {
        scaled_down(points.fold(DVec3::ZERO, |sum, point| sum + point), count.max(1) as f64)
    }
}
