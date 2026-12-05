use glam::{DQuat, DVec3};

use crate::bench_layout::BenchLayout;
use crate::bond_line::BondLine;
use crate::bond_piece::BondPiece;
use crate::bond_plane::BondPlane;
use crate::reaction_trace::ReactionTrace;
use crate::recorded_atom::RecordedAtom;
use crate::recorded_unit::RecordedUnit;
use crate::riding_atom::RidingAtom;
use crate::three_math::{lerped, normalized, rotated, scaled_down, turn_between_unit_vectors};
use crate::turn_span::TurnSpan;
use crate::turning_atom::TurningAtom;
use crate::unit_turns::UnitTurns;

pub(crate) struct RecordedUnits {
    pub(crate) unit_indices: Vec<usize>,
    units: Vec<RecordedUnit>,
}

impl RecordedUnits {
    pub(crate) fn new(
        layout: &BenchLayout,
        recording_index_by_atom: &[Option<usize>],
        trace: &ReactionTrace,
        turn_span: TurnSpan,
    ) -> Self {
        let mut unit_indices: Vec<usize> = Vec::new();

        for (atom, recording_index) in layout.atoms.iter().zip(recording_index_by_atom) {
            if recording_index.is_some() && !unit_indices.contains(&atom.unit_index) {
                unit_indices.push(atom.unit_index);
            }
        }

        let units = unit_indices
            .iter()
            .map(|&unit_index| Self::recorded_unit_of(layout, unit_index, recording_index_by_atom, trace, turn_span))
            .collect();

        Self { unit_indices, units }
    }

    pub(crate) fn place(&self, layout: &mut BenchLayout, trace: &ReactionTrace, seconds: f64, rest_blend: f64) {
        for unit in &self.units {
            for recorded in &unit.recorded {
                let atom = &mut layout.atoms[recorded.atom];

                atom.position =
                    lerped(trace.recording.position_at(recorded.recording_index, seconds), recorded.rest, rest_blend);
                atom.temperature_kelvin = trace.temperature_kelvin_at(recorded.recording_index, seconds);
                atom.radius = trace.radius_at(recorded.recording_index, seconds);
            }

            Self::carry_riders(layout, unit);
            Self::follow_atoms(layout, unit);

            if let Some(turns) = &unit.turns {
                let turn = turns.turn_at(&trace.recording, seconds, rest_blend);

                for plane in &unit.bond_planes {
                    Self::turn_bond_plane(layout, plane, turn);
                }
            }
        }
    }

    fn carry_riders(layout: &mut BenchLayout, unit: &RecordedUnit) {
        if unit.riding.is_empty() {
            return;
        }

        let mut temperature_sum_kelvin = 0.0;
        let mut centroid = DVec3::ZERO;

        for recorded in &unit.recorded {
            centroid += layout.atoms[recorded.atom].position;
            temperature_sum_kelvin += layout.atoms[recorded.atom].temperature_kelvin;
        }

        let shift = scaled_down(centroid, unit.recorded.len() as f64) - unit.recorded_rest_centroid;

        for riding in &unit.riding {
            let atom = &mut layout.atoms[riding.atom];

            atom.position = riding.rest + shift;
            atom.temperature_kelvin = temperature_sum_kelvin / unit.recorded.len() as f64;
        }
    }

    fn follow_atoms(layout: &mut BenchLayout, unit: &RecordedUnit) {
        let mut centroid = DVec3::ZERO;

        for recorded in &unit.recorded {
            centroid += layout.atoms[recorded.atom].position;
        }

        for riding in &unit.riding {
            centroid += layout.atoms[riding.atom].position;
        }

        layout.units[unit.unit_index].center = scaled_down(centroid, (unit.recorded.len() + unit.riding.len()) as f64);
    }

    fn turn_bond_plane(layout: &mut BenchLayout, plane: &BondPlane, turn: DQuat) {
        let bond = &layout.bonds[plane.bond];
        let from = layout.atoms[bond.from].position;
        let to = layout.atoms[bond.to].position;
        let turned_axis = rotated(plane.rest_axis, turn);
        let shown_axis = normalized(to - from);
        let swing = turn_between_unit_vectors(turned_axis, shown_axis);
        let mut side = rotated(rotated(plane.rest_perpendicular, turn), swing);

        side.x += from.x * 0.5;
        side.y += from.y * 0.5;
        side.z += from.z * 0.5;
        side.x += to.x * 0.5;
        side.y += to.y * 0.5;
        side.z += to.z * 0.5;
        layout.bonds[plane.bond].side_point = side;
    }

    fn recorded_unit_of(
        layout: &BenchLayout,
        unit_index: usize,
        recording_index_by_atom: &[Option<usize>],
        trace: &ReactionTrace,
        turn_span: TurnSpan,
    ) -> RecordedUnit {
        let mut recorded = Vec::new();
        let mut riding = Vec::new();

        for (index, atom) in layout.atoms.iter().enumerate().filter(|(_, atom)| atom.unit_index == unit_index) {
            match recording_index_by_atom[index] {
                Some(recording_index) => {
                    recorded.push(RecordedAtom { atom: index, recording_index, rest: atom.position })
                }
                None => riding.push(RidingAtom { atom: index, rest: atom.position }),
            }
        }

        let bond_planes: Vec<BondPlane> = layout
            .bonds
            .iter()
            .enumerate()
            .filter(|(_, bond)| {
                layout.atoms[bond.from].unit_index == unit_index && BondLine::draws_side_lines(bond.kind)
            })
            .map(|(index, bond)| {
                let from = layout.atoms[bond.from].position;
                let to = layout.atoms[bond.to].position;

                BondPlane {
                    bond: index,
                    rest_axis: normalized(to - from),
                    rest_perpendicular: BondPiece::perpendicular(from, to, bond.side_point),
                }
            })
            .collect();
        let recorded_rest_centroid = scaled_down(
            recorded.iter().fold(DVec3::ZERO, |sum, atom: &RecordedAtom| sum + atom.rest),
            recorded.len() as f64,
        );
        let turns = (!bond_planes.is_empty()).then(|| {
            let turning: Vec<TurningAtom> = recorded
                .iter()
                .map(|atom| TurningAtom { recording_index: atom.recording_index, rest: atom.rest })
                .collect();

            UnitTurns::new(&trace.recording, &turning, turn_span)
        });

        RecordedUnit { unit_index, recorded, riding, recorded_rest_centroid, bond_planes, turns }
    }
}
