use std::collections::HashMap;

use reaction_lab_render::glam::DVec3;
use reaction_lab_render::wgpu::Color;
use reaction_lab_render::{
    AtomPick, BondKind, BondPick, LayoutUnit, Phase, SymmetryAxisGuide, SymmetryGuideSet, UnitAtom, UnitBond,
};

use crate::atom_balls::AtomBalls;
use crate::builder_target::BuilderTarget;
use crate::element_summary::ElementSummary;
use crate::placed_sketch::PlacedSketch;

pub(crate) struct SketchUnits;

impl SketchUnits {
    pub(crate) const UNIT_ID: &str = "sketch";
    const OPEN_VALENCE_RADIUS: f64 = 0.12;
    const GUIDE_PADDING: f64 = 0.6;

    pub(crate) fn unit_of(
        placed: &PlacedSketch,
        elements: &[ElementSummary],
        open_valence_color: Color,
    ) -> Option<LayoutUnit> {
        if placed.sketch.atoms.is_empty() {
            return None;
        }

        let elements_by_symbol: HashMap<&str, &ElementSummary> =
            elements.iter().map(|element| (element.symbol.as_str(), element)).collect();
        let mut atoms: Vec<UnitAtom> = placed
            .sketch
            .atoms
            .iter()
            .enumerate()
            .map(|(index, atom)| {
                let element = elements_by_symbol.get(atom.symbol.as_str()).copied();

                UnitAtom {
                    symbol: atom.symbol.clone(),
                    phase: Phase::Gas,
                    color: AtomBalls::color_of(element),
                    radius: AtomBalls::covalent_radius_of(element),
                    position: placed.positions.get(index).copied().unwrap_or(DVec3::ZERO),
                    ion: None,
                }
            })
            .collect();
        let atom_count = atoms.len();

        atoms.extend(placed.open_valence_positions.iter().map(|position| UnitAtom {
            symbol: String::new(),
            phase: Phase::Gas,
            color: open_valence_color,
            radius: Self::OPEN_VALENCE_RADIUS,
            position: *position,
            ion: None,
        }));

        let mut bonds: Vec<UnitBond> = placed
            .sketch
            .bonds
            .iter()
            .map(|bond| UnitBond {
                from: bond.from,
                to: bond.to,
                kind: match bond.order {
                    2 => BondKind::Double,
                    3 => BondKind::Triple,
                    _ => BondKind::Single,
                },
            })
            .collect();

        bonds.extend(placed.open_valence_owners.iter().enumerate().map(|(stub, owner)| UnitBond {
            from: *owner,
            to: atom_count + stub,
            kind: BondKind::Hydrogen,
        }));

        Some(LayoutUnit {
            id: Self::UNIT_ID.to_string(),
            substance_id: Self::UNIT_ID.to_string(),
            atoms,
            bonds,
            crystallite: false,
        })
    }

    pub(crate) fn atom_target(placed: &PlacedSketch, pick: &AtomPick) -> Option<BuilderTarget> {
        if pick.unit_id != Self::UNIT_ID {
            return None;
        }

        let count = placed.sketch.atoms.len();

        if pick.atom_index < count {
            return placed.sketch.key_at(pick.atom_index).map(BuilderTarget::Atom);
        }

        let stub = pick.atom_index - count;
        let owner = *placed.open_valence_owners.get(stub)?;

        placed.sketch.key_at(owner).map(|owner_key| BuilderTarget::OpenValence { owner_key, stub })
    }

    pub(crate) fn bond_target(placed: &PlacedSketch, pick: &BondPick) -> Option<BuilderTarget> {
        let count = placed.sketch.atoms.len();

        if pick.unit_id != Self::UNIT_ID || pick.from_index >= count || pick.to_index >= count {
            return None;
        }

        Some(BuilderTarget::Bond(placed.sketch.key_at(pick.from_index)?, placed.sketch.key_at(pick.to_index)?))
    }

    pub(crate) fn atom_index_of(placed: &PlacedSketch, target: BuilderTarget) -> Option<usize> {
        match target {
            BuilderTarget::Atom(key) => placed.sketch.index_of_key(key),
            BuilderTarget::OpenValence { stub, .. } => {
                (stub < placed.open_valence_positions.len()).then_some(placed.sketch.atoms.len() + stub)
            }
            BuilderTarget::Bond(..) => None,
        }
    }

    pub(crate) fn guides_of(placed: &PlacedSketch, first_atom_position: DVec3) -> Option<SymmetryGuideSet> {
        let group = placed.point_group.as_ref()?;
        let first = *placed.positions.first()?;
        let offset = first_atom_position - first;
        let radius = placed.positions.iter().map(|position| position.distance(group.center)).fold(0.0, f64::max);

        Some(SymmetryGuideSet {
            center: group.center + offset,
            radius: radius + Self::GUIDE_PADDING,
            axes: group
                .axes
                .iter()
                .map(|(direction, order)| SymmetryAxisGuide { direction: *direction, order: *order })
                .collect(),
            plane_normals: group.plane_normals.clone(),
            inversion_center: group.inversion_center,
        })
    }
}
