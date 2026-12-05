use crate::easing::progress_between;
use crate::gas_obstacle::GasObstacle;
use crate::gas_run::GasRun;
use crate::gas_settings::GasSettings;
use crate::gas_source::GasSource;
use crate::recorded_bond::RecordedBond;
use crate::three_math::{distance_between, scaled_down};
use crate::warm_atom::WarmAtom;

pub(crate) struct GasFeed {
    run: GasRun,
    flame_bonds: Vec<RecordedBond>,
    vapor_oxygens: Vec<usize>,
    obstacle_atoms: Vec<usize>,
    particle_atoms: Vec<usize>,
}

impl GasFeed {
    const HEATING_PER_SECOND: f64 = 8.0;
    const HEAT_RADIUS_SHARE: f64 = 1.3;
    const WARM_KELVIN: f64 = 5.0;
    const BOND_SOURCE_RADIUS_ANGSTROM: f64 = 0.6;
    const FLAME_PER_BOND: f64 = 1.5;
    const WATER_SOURCE_RADIUS_ANGSTROM: f64 = 0.45;
    const VAPOR_PER_WATER: f64 = 12.0;
    const RELEASE_HALF_WIDTH_SECONDS: f64 = 0.1;
    const VAPOR_SPREAD_SECONDS: f64 = 0.6;
    const VELOCITY_SPAN_SECONDS: f64 = 1.0 / 60.0;
    const FLAME_SOURCE_SLOTS: usize = 16;
    const VAPOR_SOURCE_SLOTS: usize = 8;
    const PARTICLE_SOURCE_SLOTS: usize = 12;
    const PARTICLE_SOURCE_RADIUS_ANGSTROM: f64 = 1.0;
    const PARTICLES_PER_ATOM: f64 = 5.0;
    const PARTICLE_LEAD_SECONDS: f64 = 0.1;
    const PARTICLE_GROWTH_SECONDS: f64 = 1.2;

    pub(crate) fn new(run: GasRun) -> Self {
        let atom_indices: Vec<usize> = (0..run.trace.atom_count).collect();
        let particle_indices = run.particles.as_ref().map_or(&[][..], |particles| &particles.atom_indices);

        Self {
            flame_bonds: Self::evenly_picked(&run.trace.forming_bonds, Self::FLAME_SOURCE_SLOTS),
            vapor_oxygens: Self::evenly_picked(&run.water_oxygens, Self::VAPOR_SOURCE_SLOTS),
            obstacle_atoms: Self::evenly_picked(&atom_indices, GasSettings::MAX_OBSTACLES),
            particle_atoms: Self::evenly_picked(particle_indices, Self::PARTICLE_SOURCE_SLOTS),
            run,
        }
    }

    pub(crate) fn run(&self) -> &GasRun {
        &self.run
    }

    pub(crate) fn reach_at(&self, seconds: f64) -> f64 {
        let trace = &self.run.trace;

        (0..trace.atom_count).fold(0.0, |reach: f64, atom_index| {
            reach.max(
                distance_between(trace.place_at(atom_index, seconds), trace.meeting)
                    + trace.radius_at(atom_index, seconds),
            )
        })
    }

    pub(crate) fn sources_at(&self, seconds: f64) -> Vec<GasSource> {
        let trace = &self.run.trace;
        let warm_atoms: Vec<WarmAtom> = (0..trace.atom_count)
            .map(|atom_index| WarmAtom {
                atom_index,
                rise_kelvin: trace.temperature_kelvin_at(atom_index, seconds) - trace.ambient_kelvin,
            })
            .collect();
        let mean_rise_kelvin =
            warm_atoms.iter().fold(0.0, |sum, atom| sum + atom.rise_kelvin) / trace.atom_count.max(1) as f64;
        let mut sources = self.flame_sources_at(seconds);

        sources.extend(self.vapor_sources_at(seconds));
        sources.extend(self.particle_sources_at(seconds, mean_rise_kelvin));

        let slots = GasSettings::MAX_SOURCES.saturating_sub(sources.len());

        sources.extend(self.heat_sources_at(seconds, warm_atoms, slots));

        sources
    }

    pub(crate) fn obstacles_at(&self, seconds: f64) -> Vec<GasObstacle> {
        let trace = &self.run.trace;

        self.obstacle_atoms
            .iter()
            .map(|&atom_index| {
                let ahead = trace.place_at(atom_index, seconds + Self::VELOCITY_SPAN_SECONDS);
                let behind = trace.place_at(atom_index, seconds - Self::VELOCITY_SPAN_SECONDS);

                GasObstacle {
                    place: trace.place_at(atom_index, seconds),
                    velocity: scaled_down(ahead - behind, 2.0 * Self::VELOCITY_SPAN_SECONDS),
                    radius: trace.radius_at(atom_index, seconds),
                }
            })
            .collect()
    }

    fn flame_sources_at(&self, seconds: f64) -> Vec<GasSource> {
        let trace = &self.run.trace;
        let release_seconds = trace.schedule.release_seconds;
        let forming_per_second = if self.run.releases_heat {
            Self::forming_rate_at(
                release_seconds - Self::RELEASE_HALF_WIDTH_SECONDS,
                release_seconds + Self::RELEASE_HALF_WIDTH_SECONDS,
                seconds,
            )
        } else {
            0.0
        };

        if forming_per_second == 0.0 || self.flame_bonds.is_empty() {
            return Vec::new();
        }

        let flame_per_second = (Self::FLAME_PER_BOND * forming_per_second * trace.forming_bonds.len() as f64)
            / self.flame_bonds.len() as f64;

        self.flame_bonds
            .iter()
            .map(|bond| GasSource {
                flame_per_second,
                ..GasSource::formed(
                    (trace.place_at(bond.first_atom_index, seconds) + trace.place_at(bond.second_atom_index, seconds))
                        * 0.5,
                    Self::BOND_SOURCE_RADIUS_ANGSTROM,
                )
            })
            .collect()
    }

    fn vapor_sources_at(&self, seconds: f64) -> Vec<GasSource> {
        let trace = &self.run.trace;
        let release_seconds = trace.schedule.release_seconds;
        let steaming_per_second = Self::forming_rate_at(
            release_seconds - Self::RELEASE_HALF_WIDTH_SECONDS,
            release_seconds + Self::VAPOR_SPREAD_SECONDS,
            seconds,
        );

        if steaming_per_second == 0.0 || self.vapor_oxygens.is_empty() {
            return Vec::new();
        }

        let vapor_per_second = (Self::VAPOR_PER_WATER * steaming_per_second * self.run.water_oxygens.len() as f64)
            / self.vapor_oxygens.len() as f64;

        self.vapor_oxygens
            .iter()
            .map(|&atom_index| GasSource {
                vapor_per_second,
                ..GasSource::formed(trace.place_at(atom_index, seconds), Self::WATER_SOURCE_RADIUS_ANGSTROM)
            })
            .collect()
    }

    fn particle_sources_at(&self, seconds: f64, mean_rise_kelvin: f64) -> Vec<GasSource> {
        let trace = &self.run.trace;
        let release_seconds = trace.schedule.release_seconds;
        let forming_per_second = Self::forming_rate_at(
            release_seconds - Self::PARTICLE_LEAD_SECONDS,
            release_seconds + Self::PARTICLE_GROWTH_SECONDS,
            seconds,
        );
        let Some(particles) = &self.run.particles else {
            return Vec::new();
        };

        if forming_per_second == 0.0 || self.particle_atoms.is_empty() {
            return Vec::new();
        }

        let particles_per_second =
            (Self::PARTICLES_PER_ATOM * particles.loading * forming_per_second * particles.atom_indices.len() as f64)
                / self.particle_atoms.len() as f64;

        self.particle_atoms
            .iter()
            .map(|&atom_index| GasSource {
                target_kelvin: mean_rise_kelvin,
                heating_per_second: Self::HEATING_PER_SECOND,
                particles_per_second,
                ..GasSource::formed(trace.place_at(atom_index, seconds), Self::PARTICLE_SOURCE_RADIUS_ANGSTROM)
            })
            .collect()
    }

    fn heat_sources_at(&self, seconds: f64, atoms: Vec<WarmAtom>, slots: usize) -> Vec<GasSource> {
        let trace = &self.run.trace;
        let mut warm_atoms: Vec<WarmAtom> =
            atoms.into_iter().filter(|atom| atom.rise_kelvin > Self::WARM_KELVIN).collect();

        warm_atoms.sort_by(|first, second| second.rise_kelvin.total_cmp(&first.rise_kelvin));
        warm_atoms
            .into_iter()
            .take(slots)
            .map(|atom| GasSource {
                target_kelvin: atom.rise_kelvin,
                heating_per_second: Self::HEATING_PER_SECOND,
                ..GasSource::formed(
                    trace.place_at(atom.atom_index, seconds),
                    trace.radius_at(atom.atom_index, seconds) * Self::HEAT_RADIUS_SHARE,
                )
            })
            .collect()
    }

    fn evenly_picked<Item: Clone>(items: &[Item], slots: usize) -> Vec<Item> {
        if items.len() <= slots {
            return items.to_vec();
        }

        (0..slots).map(|slot| items[(slot * items.len()) / slots].clone()).collect()
    }

    fn forming_rate_at(start_seconds: f64, end_seconds: f64, seconds: f64) -> f64 {
        let progress = progress_between(start_seconds, end_seconds, seconds);

        (6.0 * progress * (1.0 - progress)) / (end_seconds - start_seconds)
    }
}
