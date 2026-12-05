use std::collections::HashMap;

use crate::ReactionScript;
use crate::approach_arc::ApproachArc;
use crate::atom_pair::AtomPair;
use crate::bench_layout::BenchLayout;
use crate::dynamics_input::DynamicsInput;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::gathering::Gathering;
use crate::indexed_bond::IndexedBond;
use crate::simulated_atom::SimulatedAtom;

pub(crate) struct DynamicsSources<'a> {
    pub(crate) script: &'a ReactionScript,
    pub(crate) schedule: DynamicsSchedule,
    pub(crate) atom_pairs: &'a [AtomPair],
    pub(crate) before: &'a BenchLayout,
    pub(crate) after: &'a BenchLayout,
    pub(crate) reactant_bonds: &'a [usize],
    pub(crate) product_bonds: &'a [usize],
    pub(crate) reactant_index_by_atom: &'a [Option<usize>],
    pub(crate) product_index_by_atom: &'a [Option<usize>],
    pub(crate) reactant_unit_ids: &'a [String],
    pub(crate) product_unit_ids: &'a [String],
    pub(crate) gathering: &'a Gathering,
}

impl DynamicsSources<'_> {
    const UNKNOWN_ELEMENT_MASS: f64 = 12.0;

    pub(crate) fn input(&self) -> DynamicsInput {
        let mut approach_arc_by_unit_id: HashMap<String, ApproachArc> = HashMap::new();

        for (unit_id, slot) in &self.gathering.center_by_unit_id {
            if let Some(unit) = self.before.unit_named(unit_id) {
                approach_arc_by_unit_id
                    .insert(unit_id.clone(), ApproachArc::of(unit.center, *slot, self.gathering.meeting));
            }
        }

        DynamicsInput {
            atoms: self
                .atom_pairs
                .iter()
                .map(|pair| {
                    let atom = &self.before.atoms[pair.reactant];

                    SimulatedAtom {
                        symbol: atom.symbol.clone(),
                        mass: self
                            .script
                            .mass_by_symbol
                            .get(&atom.symbol)
                            .copied()
                            .unwrap_or(Self::UNKNOWN_ELEMENT_MASS),
                        radius: atom.radius,
                    }
                })
                .collect(),
            reactant_rest: self
                .atom_pairs
                .iter()
                .flat_map(|pair| self.before.atoms[pair.reactant].position.to_array())
                .collect(),
            product_rest: self
                .atom_pairs
                .iter()
                .flat_map(|pair| self.after.atoms[pair.product].position.to_array())
                .collect(),
            reactant_bonds: Self::indexed_bonds_of(self.before, self.reactant_bonds, self.reactant_index_by_atom),
            product_bonds: Self::indexed_bonds_of(self.after, self.product_bonds, self.product_index_by_atom),
            reactant_unit_ids: self.reactant_unit_ids.to_vec(),
            product_unit_ids: self.product_unit_ids.to_vec(),
            approach_arc_by_unit_id,
            schedule: self.schedule,
            energetics: self.script.energetics,
            ambient_kelvin: self.script.ambient_kelvin,
            random_seed: self.script.random_seed.clone(),
        }
    }

    fn indexed_bonds_of(layout: &BenchLayout, bonds: &[usize], index_by_atom: &[Option<usize>]) -> Vec<IndexedBond> {
        bonds
            .iter()
            .filter_map(|&bond| {
                let placed = &layout.bonds[bond];

                Some(IndexedBond {
                    first: index_by_atom[placed.from]?,
                    second: index_by_atom[placed.to]?,
                    kind: placed.kind,
                })
            })
            .collect()
    }
}
