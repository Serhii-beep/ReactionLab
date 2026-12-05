use glam::DVec3;

use crate::incandescence::Incandescence;
use crate::js_round::js_round;
use crate::matter::{FLAME_CEILING_KELVIN, ROOM_TEMPERATURE_KELVIN};
use crate::random_draws::RandomDraws;
use crate::reaction_trace::ReactionTrace;
use crate::recorded_bond::RecordedBond;
use crate::spark_launch::SparkLaunch;
use crate::spark_style::SparkStyle;
use crate::three_math::{distance_between, dot_of, length_of, lerped, normalized, scaled_down};
use crate::value_spread::ValueSpread;

pub(crate) struct SparkPlanner<'trace> {
    trace: &'trace ReactionTrace,
    draws: RandomDraws,
    launches: Vec<SparkLaunch>,
}

impl SparkPlanner<'_> {
    const UP: DVec3 = DVec3::new(0.0, 1.0, 0.0);
    const CONTACT_LEAD_SECONDS: f64 = 0.2;
    const CONTACT_SCAN_SECONDS: f64 = 1.0 / 120.0;
    const CONTACT_CLOSING_ANGSTROM: f64 = 0.02;
    const SNAP_STRETCH: f64 = 1.3;
    const SNAP_SCAN_SECONDS: f64 = 1.0 / 240.0;
    const SNAP_SCAN_PAST_SWITCH_SECONDS: f64 = 0.3;
    const BURST_HEAT_DELAY_SECONDS: f64 = 0.06;
    const BURST_UPWARD_BIAS: f64 = 0.35;
    const EMBER_SCAN_SECONDS: f64 = 1.0 / 60.0;
    const EMBER_SURFACE_SHARE: f64 = 0.95;
    const EMBER_CARRIED_SHARE: f64 = 0.75;
    const EMBER_CARRIED_LIMIT_ANGSTROM_PER_SECOND: f64 = 2.0;
    const EMBER_RISE_ANGSTROM_PER_SECOND: f64 = 0.35;
    const VELOCITY_SPAN_SECONDS: f64 = 1.0 / 120.0;
    const CONTACT_TANGENT_SHARE: f64 = 0.85;
    const SNAP_JET_SPREAD: f64 = 0.45;

    pub(crate) fn plan(trace: &ReactionTrace) -> Vec<SparkLaunch> {
        let mut planner = SparkPlanner {
            trace,
            draws: RandomDraws::new(&format!("{}:sparks", trace.random_seed)),
            launches: Vec::new(),
        };

        for bond in &trace.forming_bonds {
            if trace.reactant_unit_ids[bond.first_atom_index] != trace.reactant_unit_ids[bond.second_atom_index] {
                planner.contact(bond);
            }

            planner.burst(bond);
        }

        for bond in &trace.breaking_bonds {
            planner.snap(bond);
        }

        for atom_index in 0..trace.atom_count {
            planner.embers(atom_index);
        }

        let mut launches = planner.shuffled();

        launches.truncate(SparkLaunch::SLOTS);

        launches
    }

    fn contact(&mut self, bond: &RecordedBond) {
        let style = SparkStyle::CONTACT;
        let seconds = self.contact_seconds_of(bond);
        let kelvin = self.hottest_of(bond, self.trace.schedule.switch_start_seconds);
        let first_radius = self.trace.radius_at(bond.first_atom_index, seconds);
        let (first, second) = self.places_at(bond, seconds);
        let normal = normalized(second - first);
        let contact = lerped(
            first,
            second,
            first_radius / (first_radius + self.trace.radius_at(bond.second_atom_index, seconds)),
        );
        let carried = self.bond_velocity_at(bond, seconds);

        for _ in 0..self.count_of(&style, kelvin) {
            let spray = self.direction();
            let spray = normalized(spray + normal * (-Self::CONTACT_TANGENT_SHARE * dot_of(spray, normal)));
            let speed = self.within(style.speed_angstrom_per_second);

            self.launch(&style, seconds, contact, spray * speed + carried, kelvin);
        }
    }

    fn snap(&mut self, bond: &RecordedBond) {
        let style = SparkStyle::SNAP;
        let Some(seconds) = self.snap_seconds_of(bond) else {
            return;
        };
        let kelvin = self.hottest_of(bond, seconds);
        let (first, second) = self.places_at(bond, seconds);
        let axis = normalized(second - first);
        let midpoint = (first + second) * 0.5;

        for index in 0..self.count_of(&style, kelvin) {
            let sign = if index % 2 == 0 { 1.0 } else { -1.0 };
            let jet = normalized(axis * sign + self.direction() * Self::SNAP_JET_SPREAD);
            let speed = self.within(style.speed_angstrom_per_second);

            self.launch(&style, seconds, midpoint, jet * speed, kelvin);
        }
    }

    fn burst(&mut self, bond: &RecordedBond) {
        let style = SparkStyle::BURST;
        let seconds = self.trace.schedule.release_seconds;
        let kelvin = self.hottest_of(bond, seconds + Self::BURST_HEAT_DELAY_SECONDS);
        let (first, second) = self.places_at(bond, seconds);
        let midpoint = (first + second) * 0.5;
        let carried = self.bond_velocity_at(bond, seconds);

        for _ in 0..self.count_of(&style, kelvin) {
            let outward = normalized(self.direction() + Self::UP * Self::BURST_UPWARD_BIAS);
            let speed = self.within(style.speed_angstrom_per_second);

            self.launch(&style, seconds, midpoint, outward * speed + carried, kelvin);
        }
    }

    fn embers(&mut self, atom_index: usize) {
        let style = SparkStyle::EMBER;
        let schedule = self.trace.schedule;
        let mut seconds = schedule.collision_start_seconds;

        while seconds <= schedule.duration_seconds {
            let kelvin = self.trace.temperature_kelvin_at(atom_index, seconds);
            let chance = style.count_at_full_heat
                * Self::hotness_of(kelvin, self.trace.ambient_kelvin)
                * Self::EMBER_SCAN_SECONDS;

            if self.draws.uniform() < chance {
                self.shed_ember(&style, atom_index, seconds, kelvin);
            }

            seconds += Self::EMBER_SCAN_SECONDS;
        }
    }

    fn shed_ember(&mut self, style: &SparkStyle, atom_index: usize, seconds: f64, kelvin: f64) {
        let outward = self.direction();
        let surface = self.trace.place_at(atom_index, seconds)
            + outward * (self.trace.radius_at(atom_index, seconds) * Self::EMBER_SURFACE_SHARE);
        let carried = Self::clamped_length(
            self.atom_velocity_at(atom_index, seconds) * Self::EMBER_CARRIED_SHARE,
            0.0,
            Self::EMBER_CARRIED_LIMIT_ANGSTROM_PER_SECOND,
        );
        let speed = self.within(style.speed_angstrom_per_second);
        let drift = carried + outward * speed + Self::UP * Self::EMBER_RISE_ANGSTROM_PER_SECOND;

        self.launch(style, seconds, surface, drift, kelvin);
    }

    fn contact_seconds_of(&self, bond: &RecordedBond) -> f64 {
        let schedule = self.trace.schedule;
        let mut closest = f64::INFINITY;
        let mut contact_seconds = schedule.collision_start_seconds;
        let mut seconds = schedule.collision_start_seconds - Self::CONTACT_LEAD_SECONDS;

        while seconds <= schedule.switch_end_seconds {
            let gap = self.length_at(bond, seconds)
                - self.trace.radius_at(bond.first_atom_index, seconds)
                - self.trace.radius_at(bond.second_atom_index, seconds);

            if gap < closest - Self::CONTACT_CLOSING_ANGSTROM {
                closest = gap;
                contact_seconds = seconds;
            }

            if gap < 0.0 {
                break;
            }

            seconds += Self::CONTACT_SCAN_SECONDS;
        }

        contact_seconds
    }

    fn snap_seconds_of(&self, bond: &RecordedBond) -> Option<f64> {
        let schedule = self.trace.schedule;
        let rest_length = self.length_at(bond, 0.0);
        let mut seconds = schedule.collision_start_seconds;

        while seconds <= schedule.switch_end_seconds + Self::SNAP_SCAN_PAST_SWITCH_SECONDS {
            if self.length_at(bond, seconds) > rest_length * Self::SNAP_STRETCH {
                return Some(seconds);
            }

            seconds += Self::SNAP_SCAN_SECONDS;
        }

        None
    }

    fn launch(&mut self, style: &SparkStyle, seconds: f64, place: DVec3, velocity: DVec3, kelvin: f64) {
        let delay_seconds = self.within(style.delay_seconds);
        let cooling_seconds = self.within(style.cooling_seconds);
        let width_pixels = self.within(style.width_pixels);

        self.launches.push(SparkLaunch {
            seconds: seconds + delay_seconds,
            place,
            velocity,
            kelvin,
            drag_per_second: style.drag_per_second,
            lift_angstrom_per_second_squared: style.lift_angstrom_per_second_squared,
            cooling_seconds,
            width_pixels,
        });
    }

    fn hottest_of(&self, bond: &RecordedBond, seconds: f64) -> f64 {
        self.trace
            .temperature_kelvin_at(bond.first_atom_index, seconds)
            .max(self.trace.temperature_kelvin_at(bond.second_atom_index, seconds))
    }

    fn count_of(&self, style: &SparkStyle, kelvin: f64) -> usize {
        js_round(style.count_at_full_heat * Self::hotness_of(kelvin, self.trace.ambient_kelvin)) as usize
    }

    fn places_at(&self, bond: &RecordedBond, seconds: f64) -> (DVec3, DVec3) {
        (self.trace.place_at(bond.first_atom_index, seconds), self.trace.place_at(bond.second_atom_index, seconds))
    }

    fn length_at(&self, bond: &RecordedBond, seconds: f64) -> f64 {
        let (first, second) = self.places_at(bond, seconds);

        distance_between(first, second)
    }

    fn atom_velocity_at(&self, atom_index: usize, seconds: f64) -> DVec3 {
        let ahead = self.trace.place_at(atom_index, seconds + Self::VELOCITY_SPAN_SECONDS);
        let behind = self.trace.place_at(atom_index, seconds - Self::VELOCITY_SPAN_SECONDS);

        scaled_down(ahead - behind, 2.0 * Self::VELOCITY_SPAN_SECONDS)
    }

    fn bond_velocity_at(&self, bond: &RecordedBond, seconds: f64) -> DVec3 {
        (self.atom_velocity_at(bond.first_atom_index, seconds) + self.atom_velocity_at(bond.second_atom_index, seconds))
            * 0.5
    }

    fn direction(&mut self) -> DVec3 {
        normalized(DVec3::new(self.draws.standard_normal(), self.draws.standard_normal(), self.draws.standard_normal()))
    }

    fn within(&mut self, spread: ValueSpread) -> f64 {
        spread.minimum + (spread.maximum - spread.minimum) * self.draws.uniform()
    }

    fn shuffled(&mut self) -> Vec<SparkLaunch> {
        let mut launches = std::mem::take(&mut self.launches);

        for index in (1..launches.len()).rev() {
            let swap_index = (self.draws.uniform() * (index + 1) as f64).floor() as usize;

            launches.swap(index, swap_index);
        }

        launches
    }

    fn hotness_of(kelvin: f64, ambient_kelvin: f64) -> f64 {
        let room_start_kelvin = kelvin - ambient_kelvin + ROOM_TEMPERATURE_KELVIN;

        ((room_start_kelvin - Incandescence::DRAPER_POINT_KELVIN)
            / (FLAME_CEILING_KELVIN - Incandescence::DRAPER_POINT_KELVIN))
            .clamp(0.0, 1.0)
    }

    fn clamped_length(vector: DVec3, minimum: f64, maximum: f64) -> DVec3 {
        let length = length_of(vector);

        scaled_down(vector, if length == 0.0 { 1.0 } else { length }) * minimum.max(maximum.min(length))
    }
}
