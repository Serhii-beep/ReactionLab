use glam::DVec3;

use crate::bond_line::BondLine;
use crate::bond_stroke::BondStroke;
use crate::placed_atom::PlacedAtom;
use crate::placed_bond::PlacedBond;
use crate::stroke_pattern::StrokePattern;

pub(crate) struct BondPiece {
    pub(crate) atom: usize,
    pub(crate) start: DVec3,
    pub(crate) end: DVec3,
    pub(crate) radius: f64,
    pub(crate) stroke: BondStroke,
}

impl BondPiece {
    const PERPENDICULAR_EPSILON: f64 = 1e-6;
    const MIN_STRENGTH: f64 = 0.02;

    pub(crate) fn drawn_of(bond: &PlacedBond, atoms: &[PlacedAtom]) -> Vec<Self> {
        Self::pieces_of(bond, atoms, Self::halves)
    }

    pub(crate) fn outlined_of(bond: &PlacedBond, atoms: &[PlacedAtom]) -> Vec<Self> {
        Self::pieces_of(bond, atoms, Self::whole)
    }

    fn pieces_of(
        bond: &PlacedBond,
        atoms: &[PlacedAtom],
        solid_line_pieces: fn(&PlacedBond, &[PlacedAtom], &BondLine, DVec3) -> Vec<Self>,
    ) -> Vec<Self> {
        if bond.strength < Self::MIN_STRENGTH {
            return Vec::new();
        }

        let perpendicular = Self::perpendicular(atoms[bond.from].position, atoms[bond.to].position, bond.side_point);
        let mut pieces = Vec::new();

        for line in BondLine::lines_of(bond.kind, bond.partial) {
            let shift = perpendicular * line.offset;

            match line.stroke.pattern() {
                None => pieces.extend(solid_line_pieces(bond, atoms, line, shift)),
                Some(pattern) => pieces.extend(Self::patterned(bond, atoms, line, shift, &pattern)),
            }
        }

        pieces
    }

    fn whole(bond: &PlacedBond, atoms: &[PlacedAtom], line: &BondLine, shift: DVec3) -> Vec<Self> {
        vec![Self {
            atom: bond.from,
            start: atoms[bond.from].position + shift,
            end: atoms[bond.to].position + shift,
            radius: line.radius * bond.strength,
            stroke: line.stroke,
        }]
    }

    fn halves(bond: &PlacedBond, atoms: &[PlacedAtom], line: &BondLine, shift: DVec3) -> Vec<Self> {
        let from = atoms[bond.from].position;
        let to = atoms[bond.to].position;
        let middle = (from + to) * 0.5 + shift;

        vec![
            Self {
                atom: bond.from,
                start: from + shift,
                end: middle,
                radius: line.radius * bond.strength,
                stroke: line.stroke,
            },
            Self {
                atom: bond.to,
                start: to + shift,
                end: middle,
                radius: line.radius * bond.strength,
                stroke: line.stroke,
            },
        ]
    }

    fn patterned(
        bond: &PlacedBond,
        atoms: &[PlacedAtom],
        line: &BondLine,
        shift: DVec3,
        pattern: &StrokePattern,
    ) -> Vec<Self> {
        let from = &atoms[bond.from];
        let to = &atoms[bond.to];
        let mut axis = to.position - from.position;
        let distance = axis.length();
        let span = distance - from.radius - to.radius;

        if span <= 0.0 {
            return Vec::new();
        }

        axis *= 1.0 / distance;

        let count = (span / pattern.period).round().max(1.0);
        let step = span / count;
        let half = axis * (pattern.duty * step / 2.0);

        (0..count as usize)
            .map(|index| {
                let along = from.radius + step * (index as f64 + 0.5);
                let center = from.position + axis * along + shift;

                Self {
                    atom: if along < distance / 2.0 { bond.from } else { bond.to },
                    start: center - half,
                    end: center + half,
                    radius: line.radius * bond.strength,
                    stroke: line.stroke,
                }
            })
            .collect()
    }

    pub(crate) fn perpendicular(from: DVec3, to: DVec3, side_point: DVec3) -> DVec3 {
        let axis = Self::normalized(to - from);
        let center = (from + to) * 0.5;
        let mut perpendicular = side_point - center;

        perpendicular -= axis * perpendicular.dot(axis);

        if perpendicular.length_squared() < Self::PERPENDICULAR_EPSILON {
            perpendicular = axis.cross(if axis.y.abs() < 0.9 { DVec3::Y } else { DVec3::X });
        }

        Self::normalized(perpendicular)
    }

    fn normalized(vector: DVec3) -> DVec3 {
        let length = vector.length();

        if length == 0.0 { vector } else { vector * (1.0 / length) }
    }
}
