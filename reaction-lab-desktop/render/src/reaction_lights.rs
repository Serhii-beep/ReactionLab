use crate::glow_source::GlowSource;
use crate::incandescence::Incandescence;
use crate::placed_atom::PlacedAtom;
use crate::reaction_light::ReactionLight;
use crate::three_math::distance_squared_between;
use crate::weighted_glow::WeightedGlow;

#[derive(Default)]
pub(crate) struct ReactionLights {
    atom_glows: Vec<WeightedGlow>,
    gas_glows: Vec<WeightedGlow>,
    lights: Vec<ReactionLight>,
}

impl ReactionLights {
    pub(crate) const MAX_LIGHTS: usize = 8;

    pub(crate) fn lights(&self) -> &[ReactionLight] {
        &self.lights
    }

    pub(crate) fn shine(&mut self, atoms: &[PlacedAtom]) {
        let incandescence = Incandescence::get();

        self.atom_glows = atoms
            .iter()
            .filter(|atom| atom.temperature_kelvin > Incandescence::DRAPER_POINT_KELVIN)
            .map(|atom| {
                WeightedGlow::of(GlowSource {
                    place: atom.position,
                    radius: atom.radius,
                    radiance: incandescence.color_of(atom.temperature_kelvin, 1.0),
                })
            })
            .filter(|glow| glow.weight > 0.0)
            .collect();
        self.gather();
    }

    pub(crate) fn glow_from_gas(&mut self, sources: &[GlowSource]) {
        self.gas_glows = sources.iter().map(|source| WeightedGlow::of(*source)).collect();
        self.gather();
    }

    fn gather(&mut self) {
        let mut glows: Vec<WeightedGlow> = self.atom_glows.iter().chain(&self.gas_glows).copied().collect();

        glows.sort_by(|first, second| second.weight.total_cmp(&first.weight));

        let seed_count = glows.len().min(Self::MAX_LIGHTS);
        let mut members_by_seed: Vec<Vec<WeightedGlow>> = glows[..seed_count].iter().map(|seed| vec![*seed]).collect();

        for glow in &glows[seed_count..] {
            let nearest = (1..seed_count).fold(0, |nearest, seed| {
                if distance_squared_between(glows[seed].place, glow.place)
                    < distance_squared_between(glows[nearest].place, glow.place)
                {
                    seed
                } else {
                    nearest
                }
            });

            members_by_seed[nearest].push(*glow);
        }

        self.lights = members_by_seed.iter().map(|members| Self::light_of(members)).collect();
    }

    fn light_of(members: &[WeightedGlow]) -> ReactionLight {
        let total_weight = members.iter().fold(0.0, |sum, member| sum + member.weight);
        let mut center = glam::DVec3::ZERO;

        for member in members {
            let share = member.weight / total_weight;

            center.x += member.place.x * share;
            center.y += member.place.y * share;
            center.z += member.place.z * share;
        }

        let spread_squared = members.iter().fold(0.0, |sum, member| {
            sum + (member.weight / total_weight)
                * (distance_squared_between(member.place, center) + member.radius * member.radius)
        });
        let mut radiance = [0.0; 3];

        for member in members {
            for (channel, value) in radiance.iter_mut().enumerate() {
                *value += member.radiance_times_area[channel];
            }
        }

        ReactionLight {
            sphere: center,
            radius: spread_squared.sqrt(),
            radiance: radiance.map(|channel| channel * (1.0 / spread_squared)),
        }
    }
}
