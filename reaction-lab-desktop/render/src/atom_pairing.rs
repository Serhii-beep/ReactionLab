use crate::atom_pair::AtomPair;
use crate::bench_layout::BenchLayout;
use crate::candidate_pair::CandidatePair;
use crate::posed_points::PosedPoints;
use crate::three_math::distance_squared_between;

pub(crate) fn pair_atoms(
    reactant_atoms: &[usize],
    product_atoms: &[usize],
    before: &BenchLayout,
    after: &BenchLayout,
    gathered: &PosedPoints,
) -> Vec<AtomPair> {
    let products_by_symbol = group_by_symbol(product_atoms, after);
    let mut atom_pairs = Vec::new();

    for (symbol, reactants_of_element) in group_by_symbol(reactant_atoms, before) {
        let products_of_element = products_by_symbol
            .iter()
            .find(|(candidate, _)| *candidate == symbol)
            .map(|(_, atoms)| atoms.as_slice())
            .unwrap_or(&[]);

        atom_pairs.extend(pair_atoms_of_element(&reactants_of_element, products_of_element, gathered));
    }

    atom_pairs
}

fn pair_atoms_of_element(reactant_atoms: &[usize], product_atoms: &[usize], gathered: &PosedPoints) -> Vec<AtomPair> {
    let mut candidates: Vec<CandidatePair> = Vec::with_capacity(reactant_atoms.len() * product_atoms.len());
    let mut paired_reactants = Vec::new();
    let mut paired_products = Vec::new();
    let mut atom_pairs = Vec::new();

    for &reactant in reactant_atoms {
        let reactant_position = gathered.reactant(reactant);

        for &product in product_atoms {
            candidates.push(CandidatePair {
                reactant,
                product,
                distance_squared: distance_squared_between(reactant_position, gathered.product(product)),
            });
        }
    }

    candidates.sort_by(|first, second| first.distance_squared.total_cmp(&second.distance_squared));

    for candidate in candidates {
        if !paired_reactants.contains(&candidate.reactant) && !paired_products.contains(&candidate.product) {
            atom_pairs.push(AtomPair { reactant: candidate.reactant, product: candidate.product });
            paired_reactants.push(candidate.reactant);
            paired_products.push(candidate.product);
        }
    }

    atom_pairs
}

fn group_by_symbol(atoms: &[usize], layout: &BenchLayout) -> Vec<(String, Vec<usize>)> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();

    for &atom in atoms {
        let symbol = &layout.atoms[atom].symbol;

        match groups.iter_mut().find(|(candidate, _)| candidate == symbol) {
            Some((_, group)) => group.push(atom),
            None => groups.push((symbol.clone(), vec![atom])),
        }
    }

    groups
}
