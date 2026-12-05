use glam::{DQuat, DVec3};

use crate::best_fit_rotation::BestFitRotation;
use crate::molecule::Molecule;
use crate::placed_product::PlacedProduct;
use crate::simulated_atom::SimulatedAtom;
use crate::three_math::{distance_between, length_of, normalized, rotated, scaled_down};

const CONTACT_SHARE: f64 = 1.05;
const NUDGE_SHARE: f64 = 0.55;
const NUDGE_ROUNDS: usize = 30;
const OVERLAP_TOLERANCE: f64 = 0.01;

pub(crate) fn formed_arrangement_of(
    current: &[DVec3],
    products: &[Molecule],
    product_rest: &[f64],
    atoms: &[SimulatedAtom],
) -> Vec<DVec3> {
    let mut placed: Vec<PlacedProduct> =
        products.iter().map(|molecule| placed_product_of(molecule, current, product_rest, atoms)).collect();

    separate_overlapping(&mut placed, atoms);

    let mut arrangement = current.to_vec();

    for product in &placed {
        for (position, &index) in product.molecule.atom_indices.iter().enumerate() {
            arrangement[index] = product.atom_positions[position];
        }
    }

    let total_mass = atoms.iter().fold(0.0, |sum, atom| sum + atom.mass);
    let mut mass_center = DVec3::ZERO;

    for (index, offset) in arrangement.iter().enumerate() {
        let share = atoms[index].mass / total_mass;

        mass_center.x += offset.x * share;
        mass_center.y += offset.y * share;
        mass_center.z += offset.z * share;
    }

    arrangement.iter().map(|&offset| offset - mass_center).collect()
}

fn placed_product_of(
    molecule: &Molecule,
    current: &[DVec3],
    product_rest: &[f64],
    atoms: &[SimulatedAtom],
) -> PlacedProduct {
    let atom_indices = &molecule.atom_indices;
    let center = mean_of(&atom_indices.iter().map(|&index| current[index]).collect::<Vec<_>>());
    let rest_points: Vec<DVec3> = atom_indices
        .iter()
        .map(|&index| DVec3::new(product_rest[index * 3], product_rest[index * 3 + 1], product_rest[index * 3 + 2]))
        .collect();
    let rest_center = mean_of(&rest_points);
    let rest_shape: Vec<DVec3> = rest_points.iter().map(|&point| point - rest_center).collect();
    let turn = if atom_indices.len() > 1 {
        let current_shape: Vec<DVec3> = atom_indices.iter().map(|&index| current[index] - center).collect();

        BestFitRotation::between(&rest_shape, &current_shape)
    } else {
        DQuat::IDENTITY
    };
    let shape: Vec<DVec3> = rest_shape.iter().map(|&offset| rotated(offset, turn)).collect();
    let reach = atom_indices.iter().zip(&shape).fold(0.0, |farthest: f64, (&index, offset)| {
        farthest.max(length_of(*offset) + atoms[index].radius * CONTACT_SHARE)
    });
    let mut placed = PlacedProduct {
        molecule: molecule.clone(),
        center,
        atom_positions: vec![DVec3::ZERO; shape.len()],
        shape,
        reach,
    };

    placed.place_atoms();

    placed
}

fn separate_overlapping(placed: &mut [PlacedProduct], atoms: &[SimulatedAtom]) {
    for _ in 0..NUDGE_ROUNDS {
        let mut nudged = false;

        for first in 0..placed.len() {
            for second in first + 1..placed.len() {
                let (head, tail) = placed.split_at_mut(second);

                nudged = nudge_apart(&mut head[first], &mut tail[0], atoms) || nudged;
            }
        }

        if !nudged {
            return;
        }
    }
}

fn nudge_apart(first: &mut PlacedProduct, second: &mut PlacedProduct, atoms: &[SimulatedAtom]) -> bool {
    let mut apart = first.center - second.center;

    if length_of(apart) > first.reach + second.reach {
        return false;
    }

    let overlap = deepest_overlap_of(first, second, atoms);

    if overlap <= OVERLAP_TOLERANCE {
        return false;
    }

    if apart.x * apart.x + apart.y * apart.y + apart.z * apart.z < 1e-6 {
        apart = DVec3::X;
    }

    let apart = normalized(apart) * (overlap * NUDGE_SHARE);

    first.center += apart;
    second.center -= apart;
    first.place_atoms();
    second.place_atoms();

    true
}

fn deepest_overlap_of(first: &PlacedProduct, second: &PlacedProduct, atoms: &[SimulatedAtom]) -> f64 {
    let mut deepest: f64 = 0.0;

    for (first_position, &first_index) in first.molecule.atom_indices.iter().enumerate() {
        for (second_position, &second_index) in second.molecule.atom_indices.iter().enumerate() {
            let reach = (atoms[first_index].radius + atoms[second_index].radius) * CONTACT_SHARE;

            deepest = deepest.max(
                reach - distance_between(first.atom_positions[first_position], second.atom_positions[second_position]),
            );
        }
    }

    deepest
}

fn mean_of(points: &[DVec3]) -> DVec3 {
    let sum = points.iter().fold(DVec3::ZERO, |sum, &point| sum + point);

    scaled_down(sum, points.len().max(1) as f64)
}
