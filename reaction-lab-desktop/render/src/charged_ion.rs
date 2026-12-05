use std::collections::HashMap;

use crate::placed_atom::PlacedAtom;

pub(crate) struct ChargedIon {
    pub(crate) charge: i32,
    pub(crate) atoms: Vec<usize>,
}

impl ChargedIon {
    pub(crate) fn all_of(atoms: &[PlacedAtom], first_atom: usize) -> Vec<Self> {
        let members: Vec<usize> = (first_atom..atoms.len()).collect();

        Self::all_among(atoms, &members)
    }

    pub(crate) fn all_among(atoms: &[PlacedAtom], members: &[usize]) -> Vec<Self> {
        let mut ions: Vec<Self> = Vec::new();
        let mut ion_by_membership: HashMap<(usize, usize), usize> = HashMap::new();

        for &index in members {
            let atom = &atoms[index];
            let Some(ion) = atom.ion else {
                continue;
            };

            match ion_by_membership.get(&(atom.unit_index, ion.index)) {
                Some(&existing) => ions[existing].atoms.push(index),
                None => {
                    ion_by_membership.insert((atom.unit_index, ion.index), ions.len());
                    ions.push(Self { charge: ion.charge, atoms: vec![index] });
                }
            }
        }

        ions
    }
}
