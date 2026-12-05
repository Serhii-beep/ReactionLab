use std::collections::{HashMap, HashSet};

use crate::BondKind;
use crate::charged_ion::ChargedIon;
use crate::ion_pair::IonPair;
use crate::placed_atom::PlacedAtom;
use crate::placed_bond::PlacedBond;

const CONTACT_TOLERANCE: f64 = 1.2;

pub(crate) fn lattice_contacts_of(atoms: &[PlacedAtom], first_atom: usize, bonds: &[PlacedBond]) -> Vec<PlacedBond> {
    let members: Vec<usize> = (first_atom..atoms.len()).collect();
    let bonds: Vec<&PlacedBond> = bonds.iter().collect();

    lattice_contacts_among(atoms, &members, &bonds)
}

pub(crate) fn lattice_contacts_among(
    atoms: &[PlacedAtom],
    members: &[usize],
    bonds: &[&PlacedBond],
) -> Vec<PlacedBond> {
    let ions = ChargedIon::all_among(atoms, members);
    let pairs = opposite_pairs_of(atoms, &ions);
    let nearest = pairs.iter().fold(f64::INFINITY, |shortest, pair| shortest.min(pair.separation));
    let partners_by_atom = partners_by_atom_of(bonds);

    pairs
        .iter()
        .filter(|pair| {
            pair.separation <= nearest * CONTACT_TOLERANCE
                && !already_bonded(&partners_by_atom, &ions[pair.cation], &ions[pair.anion])
        })
        .map(|pair| contact_bond_of(atoms, &ions[pair.cation], &ions[pair.anion]))
        .collect()
}

fn opposite_pairs_of(atoms: &[PlacedAtom], ions: &[ChargedIon]) -> Vec<IonPair> {
    let mut pairs = Vec::new();

    for (cation, cation_ion) in ions.iter().enumerate().filter(|(_, ion)| ion.charge > 0) {
        for (anion, anion_ion) in ions.iter().enumerate().filter(|(_, ion)| ion.charge < 0) {
            let separation = atoms[cation_ion.atoms[0]].position.distance(atoms[anion_ion.atoms[0]].position);

            pairs.push(IonPair { cation, anion, separation });
        }
    }

    pairs
}

fn partners_by_atom_of(bonds: &[&PlacedBond]) -> HashMap<usize, HashSet<usize>> {
    let mut partners: HashMap<usize, HashSet<usize>> = HashMap::new();

    for bond in bonds {
        partners.entry(bond.from).or_default().insert(bond.to);
        partners.entry(bond.to).or_default().insert(bond.from);
    }

    partners
}

fn already_bonded(partners_by_atom: &HashMap<usize, HashSet<usize>>, cation: &ChargedIon, anion: &ChargedIon) -> bool {
    cation.atoms.iter().any(|atom| {
        anion.atoms.iter().any(|other| partners_by_atom.get(atom).is_some_and(|partners| partners.contains(other)))
    })
}

fn contact_bond_of(atoms: &[PlacedAtom], cation: &ChargedIon, anion: &ChargedIon) -> PlacedBond {
    let mut from = cation.atoms[0];
    let mut to = anion.atoms[0];

    for &cation_atom in &cation.atoms {
        for &anion_atom in &anion.atoms {
            if atoms[cation_atom].position.distance(atoms[anion_atom].position)
                < atoms[from].position.distance(atoms[to].position)
            {
                from = cation_atom;
                to = anion_atom;
            }
        }
    }

    PlacedBond {
        from,
        to,
        kind: BondKind::Ionic,
        side_point: (atoms[from].position + atoms[to].position) * 0.5,
        strength: 1.0,
        partial: false,
    }
}
