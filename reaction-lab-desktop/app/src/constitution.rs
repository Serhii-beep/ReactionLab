use std::collections::HashSet;

use crate::heavy_atom_graph::HeavyAtomGraph;

pub(crate) struct Constitution {
    pub(crate) symbols: Vec<String>,
    pub(crate) bonds: Vec<(usize, usize)>,
}

impl Constitution {
    const HYDROGEN: &str = "H";

    pub(crate) fn same_as(&self, other: &Self) -> bool {
        if self.symbols.len() != other.symbols.len() || self.bonds.len() != other.bonds.len() {
            return false;
        }

        let left = self.heavy_atom_graph();
        let right = other.heavy_atom_graph();
        let sorted = |labels: &[String]| {
            let mut sorted = labels.to_vec();

            sorted.sort();
            sorted
        };

        left.bond_count == right.bond_count
            && sorted(&left.labels) == sorted(&right.labels)
            && Self::maps_onto(&left, &right)
    }

    fn heavy_atom_graph(&self) -> HeavyAtomGraph {
        let heavy: Vec<usize> = self
            .symbols
            .iter()
            .enumerate()
            .filter(|(_, symbol)| *symbol != Self::HYDROGEN)
            .map(|(index, _)| index)
            .collect();
        let position_of = |atom: usize| heavy.iter().position(|candidate| *candidate == atom);
        let mut hydrogens = vec![0; heavy.len()];
        let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); heavy.len()];
        let mut bond_count = 0;

        for &(from, to) in &self.bonds {
            match (position_of(from), position_of(to)) {
                (Some(from), Some(to)) => {
                    neighbors[from].push(to);
                    neighbors[to].push(from);
                    bond_count += 1;
                }
                (Some(position), None) | (None, Some(position)) => hydrogens[position] += 1,
                (None, None) => {
                    if let Some(first) = hydrogens.first_mut() {
                        *first += 1;
                    }
                }
            }
        }

        HeavyAtomGraph {
            labels: heavy
                .iter()
                .enumerate()
                .map(|(position, atom)| format!("{}{}", self.symbols[*atom], hydrogens[position]))
                .collect(),
            neighbors,
            bond_count,
        }
    }

    fn maps_onto(left: &HeavyAtomGraph, right: &HeavyAtomGraph) -> bool {
        let order = Self::search_order_of(&left.neighbors);
        let adjacent: Vec<HashSet<usize>> =
            right.neighbors.iter().map(|around| around.iter().copied().collect()).collect();
        let mut image: Vec<Option<usize>> = vec![None; left.labels.len()];
        let mut taken = vec![false; right.labels.len()];

        Self::place(0, &order, (left, right), &adjacent, (&mut image, &mut taken))
    }

    fn place(
        step: usize,
        order: &[usize],
        (left, right): (&HeavyAtomGraph, &HeavyAtomGraph),
        adjacent: &[HashSet<usize>],
        (image, taken): (&mut Vec<Option<usize>>, &mut Vec<bool>),
    ) -> bool {
        let Some(&atom) = order.get(step) else {
            return true;
        };
        let candidates: Vec<usize> = match left.neighbors[atom].iter().find_map(|neighbor| image[*neighbor]) {
            Some(mapped) => right.neighbors[mapped].clone(),
            None => (0..right.labels.len()).collect(),
        };

        for candidate in candidates {
            let fits = !taken[candidate]
                && left.labels[atom] == right.labels[candidate]
                && left.neighbors[atom].len() == right.neighbors[candidate].len()
                && left.neighbors[atom]
                    .iter()
                    .all(|neighbor| image[*neighbor].is_none_or(|mapped| adjacent[candidate].contains(&mapped)));

            if fits {
                image[atom] = Some(candidate);
                taken[candidate] = true;

                if Self::place(step + 1, order, (left, right), adjacent, (image, taken)) {
                    return true;
                }

                image[atom] = None;
                taken[candidate] = false;
            }
        }

        false
    }

    fn search_order_of(neighbors: &[Vec<usize>]) -> Vec<usize> {
        let mut order = Vec::new();
        let mut visited = vec![false; neighbors.len()];

        for start in 0..neighbors.len() {
            if visited[start] {
                continue;
            }

            visited[start] = true;
            order.push(start);

            let mut head = order.len() - 1;

            while head < order.len() {
                for &neighbor in &neighbors[order[head]] {
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        order.push(neighbor);
                    }
                }

                head += 1;
            }
        }

        order
    }
}
