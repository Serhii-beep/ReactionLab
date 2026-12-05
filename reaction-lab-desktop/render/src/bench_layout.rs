use std::ops::Range;

use glam::DVec3;

use crate::bench_bounds::BenchBounds;
use crate::lattice_contacts::lattice_contacts_of;
use crate::placed_atom::PlacedAtom;
use crate::placed_bond::PlacedBond;
use crate::placement_group::PlacementGroup;
use crate::stand_ins::StandIns;
use crate::unit_extent::UnitExtent;
use crate::unit_packing::UnitPacking;
use crate::{LayoutUnit, PlacedUnit};

#[derive(Clone)]
pub(crate) struct BenchLayout {
    pub(crate) atoms: Vec<PlacedAtom>,
    pub(crate) bonds: Vec<PlacedBond>,
    pub(crate) lattice_bonds: Vec<PlacedBond>,
    pub(crate) bounds: BenchBounds,
    pub(crate) units: Vec<PlacedUnit>,
}

impl BenchLayout {
    pub(crate) const FLOOR_CLEARANCE: f64 = 0.12;
    const GAP: f64 = 1.6;

    pub(crate) fn empty() -> Self {
        Self {
            atoms: Vec::new(),
            bonds: Vec::new(),
            lattice_bonds: Vec::new(),
            bounds: BenchBounds::EMPTY,
            units: Vec::new(),
        }
    }

    pub(crate) fn of(units: &[LayoutUnit], ambient_kelvin: f64) -> Self {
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
                    layout.place(&units[index], index, &extents[index], offset, ambient_kelvin);
                }

                if units[group.units.start].crystallite {
                    let contacts = lattice_contacts_of(&layout.atoms, first_atom, &layout.bonds[first_bond..]);

                    layout.lattice_bonds.extend(contacts);
                }
            }

            block_start += packing.width + Self::GAP;
        }

        layout
    }

    pub(crate) fn shown_bonds(&self) -> impl Iterator<Item = &PlacedBond> {
        self.bonds.iter().chain(&self.lattice_bonds)
    }

    pub(crate) fn unit_named(&self, unit_id: &str) -> Option<&PlacedUnit> {
        self.units.iter().find(|unit| unit.id == unit_id)
    }

    pub(crate) fn atom_indices_of_units(&self, unit_ids: &[String]) -> Vec<usize> {
        (0..self.atoms.len()).filter(|&index| self.in_units(self.atoms[index].unit_index, unit_ids)).collect()
    }

    pub(crate) fn bond_indices_of_units(&self, unit_ids: &[String]) -> Vec<usize> {
        (0..self.bonds.len()).filter(|&index| self.bond_touches(&self.bonds[index], unit_ids)).collect()
    }

    pub(crate) fn lattice_bonds_away_from(&self, unit_ids: &[String]) -> Vec<PlacedBond> {
        self.lattice_bonds.iter().filter(|bond| !self.bond_touches(bond, unit_ids)).cloned().collect()
    }

    pub(crate) fn lattice_bond_touches(&self, index: usize, unit_ids: &[String]) -> bool {
        self.bond_touches(&self.lattice_bonds[index], unit_ids)
    }

    pub(crate) fn staged_with(
        &self,
        mirrors: &[PlacedBond],
        stand_ins: &StandIns,
        lattice_bonds: Vec<PlacedBond>,
    ) -> Self {
        let first_atom = self.atoms.len();
        let first_unit = self.units.len();
        let mut staged = Self {
            atoms: self.atoms.clone(),
            bonds: self.bonds.clone(),
            lattice_bonds,
            bounds: self.bounds,
            units: self.units.clone(),
        };

        staged.atoms.extend(
            stand_ins.atoms.iter().map(|atom| PlacedAtom { unit_index: atom.unit_index + first_unit, ..atom.clone() }),
        );
        staged.bonds.extend(mirrors.iter().cloned());
        staged.bonds.extend(stand_ins.bonds.iter().map(|bond| PlacedBond {
            from: bond.from + first_atom,
            to: bond.to + first_atom,
            ..bond.clone()
        }));
        staged.units.extend(stand_ins.units.iter().cloned());

        staged
    }

    pub(crate) fn smallest_radius(&self) -> f64 {
        self.atoms
            .iter()
            .filter(|atom| atom.radius > 0.0)
            .fold(f64::INFINITY, |smallest, atom| smallest.min(atom.radius))
    }

    fn in_units(&self, unit_index: usize, unit_ids: &[String]) -> bool {
        unit_ids.iter().any(|unit_id| *unit_id == self.units[unit_index].id)
    }

    fn bond_touches(&self, bond: &PlacedBond, unit_ids: &[String]) -> bool {
        self.in_units(self.atoms[bond.from].unit_index, unit_ids)
            || self.in_units(self.atoms[bond.to].unit_index, unit_ids)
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

    fn place(&mut self, unit: &LayoutUnit, unit_index: usize, extent: &UnitExtent, offset: DVec3, ambient_kelvin: f64) {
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
                temperature_kelvin: ambient_kelvin,
            });
        }

        for bond in &unit.bonds {
            self.bonds.push(PlacedBond {
                from: first_atom + bond.from,
                to: first_atom + bond.to,
                kind: bond.kind,
                side_point: centroid,
                strength: 1.0,
                partial: false,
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
