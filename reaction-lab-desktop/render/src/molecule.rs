use crate::simulated_atom::SimulatedAtom;

#[derive(Clone, Debug)]
pub(crate) struct Molecule {
    pub(crate) unit_id: String,
    pub(crate) atom_indices: Vec<usize>,
    pub(crate) mass: f64,
}

impl Molecule {
    pub(crate) fn all_of(atoms: &[SimulatedAtom], unit_ids: &[String]) -> Vec<Self> {
        Self::atom_indices_by_unit_id(unit_ids)
            .into_iter()
            .map(|(unit_id, atom_indices)| {
                let mass = atom_indices.iter().fold(0.0, |sum, &index| sum + atoms[index].mass);

                Self { unit_id, atom_indices, mass }
            })
            .collect()
    }

    pub(crate) fn atom_indices_by_unit_id(unit_ids: &[String]) -> Vec<(String, Vec<usize>)> {
        let mut indices_by_unit_id: Vec<(String, Vec<usize>)> = Vec::new();

        for (index, unit_id) in unit_ids.iter().enumerate() {
            match indices_by_unit_id.iter_mut().find(|(candidate, _)| candidate == unit_id) {
                Some((_, atom_indices)) => atom_indices.push(index),
                None => indices_by_unit_id.push((unit_id.clone(), vec![index])),
            }
        }

        indices_by_unit_id
    }
}
