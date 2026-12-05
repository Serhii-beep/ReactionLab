use std::ops::Range;

use glam::DVec3;

use crate::bench_bounds::BenchBounds;
use crate::lattice_contacts::lattice_contacts_of;
use crate::placed_atom::PlacedAtom;
use crate::placed_bond::PlacedBond;
use crate::placement_group::PlacementGroup;
use crate::unit_extent::UnitExtent;
use crate::unit_packing::UnitPacking;
use crate::{LayoutUnit, PlacedUnit};

pub(crate) struct BenchLayout {
    pub(crate) atoms: Vec<PlacedAtom>,
    pub(crate) bonds: Vec<PlacedBond>,
    pub(crate) bounds: BenchBounds,
    pub(crate) units: Vec<PlacedUnit>,
}

impl BenchLayout {
    const GAP: f64 = 1.6;
    const FLOOR_CLEARANCE: f64 = 0.12;

    pub(crate) fn empty() -> Self {
        Self { atoms: Vec::new(), bonds: Vec::new(), bounds: BenchBounds::EMPTY, units: Vec::new() }
    }

    pub(crate) fn of(units: &[LayoutUnit]) -> Self {
        let extents: Vec<UnitExtent> = units.iter().map(|unit| UnitExtent::of(unit.atoms.iter())).collect();
        let groups_by_block: Vec<Vec<PlacementGroup>> = Self::blocks_by_substance(units)
            .into_iter()
            .map(|block| Self::placement_groups_of(units, &extents, block))
            .collect();
        let packings: Vec<UnitPacking> = groups_by_block
            .iter()
            .map(|groups| {
                let radii: Vec<f64> = groups.iter().map(|group| group.extent.radius).collect();

                UnitPacking::of(&radii, Self::GAP)
            })
            .collect();
        let bench_width = packings.iter().fold(0.0, |sum, packing| sum + packing.width)
            + Self::GAP * packings.len().saturating_sub(1) as f64;
        let mut layout = Self::empty();
        let mut lattice_bonds = Vec::new();
        let mut block_start = -bench_width / 2.0;

        for (groups, packing) in groups_by_block.iter().zip(&packings) {
            for (group, slot) in groups.iter().zip(&packing.centers) {
                let offset = DVec3::new(
                    block_start + packing.width / 2.0 + slot.x - group.extent.center.x,
                    Self::FLOOR_CLEARANCE - group.extent.floor,
                    slot.z - group.extent.center.z,
                );
                let first_atom = layout.atoms.len();
                let first_bond = layout.bonds.len();

                for index in group.units.clone() {
                    layout.place(&units[index], index, &extents[index], offset);
                }

                if units[group.units.start].crystallite {
                    lattice_bonds.extend(lattice_contacts_of(&layout.atoms, first_atom, &layout.bonds[first_bond..]));
                }
            }

            block_start += packing.width + Self::GAP;
        }

        layout.bonds.extend(lattice_bonds);

        layout
    }

    pub(crate) fn smallest_radius(&self) -> f64 {
        self.atoms
            .iter()
            .filter(|atom| atom.radius > 0.0)
            .fold(f64::INFINITY, |smallest, atom| smallest.min(atom.radius))
    }

    fn blocks_by_substance(units: &[LayoutUnit]) -> Vec<Range<usize>> {
        let mut blocks: Vec<Range<usize>> = Vec::new();

        for (index, unit) in units.iter().enumerate() {
            match blocks.last_mut() {
                Some(block) if units[block.start].substance_id == unit.substance_id => block.end = index + 1,
                _ => blocks.push(index..index + 1),
            }
        }

        blocks
    }

    fn placement_groups_of(units: &[LayoutUnit], extents: &[UnitExtent], block: Range<usize>) -> Vec<PlacementGroup> {
        if units[block.start].crystallite {
            let extent = UnitExtent::of(units[block.clone()].iter().flat_map(|unit| unit.atoms.iter()));

            return vec![PlacementGroup { extent, units: block }];
        }

        block.map(|index| PlacementGroup { extent: extents[index], units: index..index + 1 }).collect()
    }

    fn place(&mut self, unit: &LayoutUnit, unit_index: usize, extent: &UnitExtent, offset: DVec3) {
        let first_atom = self.atoms.len();
        let centroid = extent.center + offset;

        for atom in &unit.atoms {
            let position = atom.position + offset;

            self.bounds.expand_by_point(position + atom.radius);
            self.bounds.expand_by_point(position - atom.radius);
            self.atoms.push(PlacedAtom {
                symbol: atom.symbol.clone(),
                phase: atom.phase,
                color: atom.color,
                radius: atom.radius,
                position,
                ion: atom.ion,
                unit_index,
            });
        }

        for bond in &unit.bonds {
            self.bonds.push(PlacedBond {
                from: first_atom + bond.from,
                to: first_atom + bond.to,
                kind: bond.kind,
                side_point: centroid,
            });
        }

        self.units.push(PlacedUnit {
            id: unit.id.clone(),
            substance_id: unit.substance_id.clone(),
            center: centroid,
            radius: extent.radius,
        });
    }
}
