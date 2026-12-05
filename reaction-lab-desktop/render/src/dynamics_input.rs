use std::collections::HashMap;

use crate::ReactionEnergetics;
use crate::approach_arc::ApproachArc;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::indexed_bond::IndexedBond;
use crate::simulated_atom::SimulatedAtom;

pub(crate) struct DynamicsInput {
    pub(crate) atoms: Vec<SimulatedAtom>,
    pub(crate) reactant_rest: Vec<f64>,
    pub(crate) product_rest: Vec<f64>,
    pub(crate) reactant_bonds: Vec<IndexedBond>,
    pub(crate) product_bonds: Vec<IndexedBond>,
    pub(crate) reactant_unit_ids: Vec<String>,
    pub(crate) product_unit_ids: Vec<String>,
    pub(crate) approach_arc_by_unit_id: HashMap<String, ApproachArc>,
    pub(crate) schedule: DynamicsSchedule,
    pub(crate) energetics: ReactionEnergetics,
    pub(crate) ambient_kelvin: f64,
    pub(crate) random_seed: String,
}
