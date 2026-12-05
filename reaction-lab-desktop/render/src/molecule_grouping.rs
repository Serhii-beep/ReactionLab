use crate::molecule::Molecule;
use crate::simulated_atom::SimulatedAtom;

pub(crate) struct MoleculeGrouping {
    pub(crate) molecule_index_by_atom: Vec<usize>,
    pub(crate) mass_by_molecule: Vec<f64>,
    pub(crate) mass_share_by_atom: Vec<f64>,
    pub(crate) push_by_molecule: Vec<f64>,
}

impl MoleculeGrouping {
    pub(crate) fn of(atoms: &[SimulatedAtom], molecules: &[Molecule]) -> Self {
        let mut molecule_index_by_atom = vec![0; atoms.len()];
        let mut mass_share_by_atom = vec![0.0; atoms.len()];

        for (molecule_index, molecule) in molecules.iter().enumerate() {
            for &index in &molecule.atom_indices {
                molecule_index_by_atom[index] = molecule_index;
                mass_share_by_atom[index] = atoms[index].mass / molecule.mass;
            }
        }

        Self {
            molecule_index_by_atom,
            mass_by_molecule: molecules.iter().map(|molecule| molecule.mass).collect(),
            mass_share_by_atom,
            push_by_molecule: vec![0.0; molecules.len() * 3],
        }
    }

    pub(crate) fn add_push(
        &mut self,
        first_molecule: usize,
        second_molecule: usize,
        scaled_overlap: f64,
        separation: [f64; 3],
        core_rate: f64,
    ) {
        let first_mass = self.mass_by_molecule[first_molecule];
        let second_mass = self.mass_by_molecule[second_molecule];
        let push = ((first_mass * second_mass) / (first_mass + second_mass)) * core_rate * core_rate * scaled_overlap;

        for (axis, component) in separation.iter().enumerate() {
            self.push_by_molecule[first_molecule * 3 + axis] -= push * component;
            self.push_by_molecule[second_molecule * 3 + axis] += push * component;
        }
    }
}
