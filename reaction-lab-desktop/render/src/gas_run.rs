use crate::atom_pair::AtomPair;
use crate::bench_layout::BenchLayout;
use crate::gas_particles::GasParticles;
use crate::reaction_trace::ReactionTrace;
use crate::{GasLook, ReactionScript};

#[derive(Clone)]
pub(crate) struct GasRun {
    pub(crate) look: GasLook,
    pub(crate) trace: ReactionTrace,
    pub(crate) water_oxygens: Vec<usize>,
    pub(crate) releases_heat: bool,
    pub(crate) particles: Option<GasParticles>,
}

impl GasRun {
    pub(crate) fn of(
        script: &ReactionScript,
        atom_pairs: &[AtomPair],
        after: &BenchLayout,
        trace: &ReactionTrace,
    ) -> Option<Self> {
        let gas = script.gas.as_ref()?;
        let releases_heat = script.energetics.shown_enthalpy().unwrap_or(0.0) < 0.0;

        Some(Self {
            look: gas.look,
            trace: trace.clone(),
            water_oxygens: if releases_heat || gas.look == GasLook::Steam {
                Self::water_oxygens_of(atom_pairs, after)
            } else {
                Vec::new()
            },
            releases_heat,
            particles: gas.particles.as_ref().map(|particles| GasParticles {
                atom_indices: atom_pairs
                    .iter()
                    .enumerate()
                    .filter(|(_, pair)| {
                        let product = &after.atoms[pair.product];

                        particles.substance_ids.contains(&after.units[product.unit_index].substance_id)
                            && particles.seed_symbol.as_ref().is_none_or(|symbol| *symbol == product.symbol)
                    })
                    .map(|(atom_index, _)| atom_index)
                    .collect(),
                albedo: particles.albedo,
                loading: particles.loading,
            }),
        })
    }

    fn water_oxygens_of(atom_pairs: &[AtomPair], after: &BenchLayout) -> Vec<usize> {
        let mut symbols_by_unit: Vec<(usize, Vec<&str>)> = Vec::new();

        for pair in atom_pairs {
            let product = &after.atoms[pair.product];

            match symbols_by_unit.iter_mut().find(|(unit, _)| *unit == product.unit_index) {
                Some((_, symbols)) => symbols.push(&product.symbol),
                None => symbols_by_unit.push((product.unit_index, vec![&product.symbol])),
            }
        }

        atom_pairs
            .iter()
            .enumerate()
            .filter(|(_, pair)| {
                let product = &after.atoms[pair.product];

                product.symbol == "O"
                    && symbols_by_unit.iter().find(|(unit, _)| *unit == product.unit_index).is_some_and(
                        |(_, symbols)| {
                            let mut sorted = symbols.clone();

                            sorted.sort_unstable();
                            sorted == ["H", "H", "O"]
                        },
                    )
            })
            .map(|(atom_index, _)| atom_index)
            .collect()
    }
}
