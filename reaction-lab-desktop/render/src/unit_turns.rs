use glam::{DQuat, DVec3};

use crate::best_fit_rotation::BestFitRotation;
use crate::dynamics_recording::DynamicsRecording;
use crate::js_round::js_round;
use crate::three_math::{
    cross_of, dot_of, length_of, multiplied_turns, normalized, rotated, scaled_down, slerped, turn_between_unit_vectors,
};
use crate::turn_span::TurnSpan;
use crate::turning_atom::TurningAtom;

pub(crate) struct UnitTurns {
    turn_by_frame: Vec<f32>,
}

impl UnitTurns {
    const MAX_LINEAR_DEVIATION: f64 = 1e-3;

    pub(crate) fn new(recording: &DynamicsRecording, atoms: &[TurningAtom], span: TurnSpan) -> Self {
        Self { turn_by_frame: Self::baked_turns(recording, atoms, span) }
    }

    pub(crate) fn turn_at(&self, recording: &DynamicsRecording, seconds: f64, rest_blend: f64) -> DQuat {
        let last_frame = recording.frames.len() - 1;
        let frame_position = (seconds.max(0.0) * recording.frames_per_second).min(last_frame as f64);
        let lower_frame = frame_position.floor() as usize;
        let lower_turn = self.turn_of(lower_frame);
        let upper_turn = self.turn_of((lower_frame + 1).min(last_frame));

        slerped(slerped(lower_turn, upper_turn, frame_position - lower_frame as f64), DQuat::IDENTITY, rest_blend)
    }

    fn turn_of(&self, frame: usize) -> DQuat {
        let slot = frame * 4;

        DQuat::from_xyzw(
            f64::from(self.turn_by_frame[slot]),
            f64::from(self.turn_by_frame[slot + 1]),
            f64::from(self.turn_by_frame[slot + 2]),
            f64::from(self.turn_by_frame[slot + 3]),
        )
    }

    fn baked_turns(recording: &DynamicsRecording, atoms: &[TurningAtom], span: TurnSpan) -> Vec<f32> {
        let frames = &recording.frames;
        let frames_per_second = recording.frames_per_second;
        let mut turn_by_frame = vec![0.0_f32; frames.len() * 4];
        let rest_center = scaled_down(atoms.iter().fold(DVec3::ZERO, |sum, atom| sum + atom.rest), atoms.len() as f64);
        let rest_shape: Vec<DVec3> = atoms.iter().map(|atom| atom.rest - rest_center).collect();
        let rest_axis = Self::linear_axis_of(&rest_shape);
        let step: i64 = if span.toward_seconds < span.rest_seconds { -1 } else { 1 };
        let rest_frame = Self::nearest_frame(span.rest_seconds * frames_per_second, frames.len());
        let baked_frame_count =
            (Self::nearest_frame(span.toward_seconds * frames_per_second + step as f64, frames.len()) - rest_frame)
                .abs()
                + 1;
        let mut turn = DQuat::IDENTITY;

        for steps_from_rest in 0..baked_frame_count {
            let frame = (rest_frame + steps_from_rest * step) as usize;
            let current_shape = Self::shape_of(&frames[frame], atoms);

            turn = match rest_axis {
                None => BestFitRotation::continued(&rest_shape, &current_shape, turn),
                Some(axis) => Self::transported_along_axis(axis, &rest_shape, &current_shape, turn),
            };

            turn_by_frame[frame * 4] = turn.x as f32;
            turn_by_frame[frame * 4 + 1] = turn.y as f32;
            turn_by_frame[frame * 4 + 2] = turn.z as f32;
            turn_by_frame[frame * 4 + 3] = turn.w as f32;
        }

        turn_by_frame
    }

    fn linear_axis_of(rest_shape: &[DVec3]) -> Option<DVec3> {
        let squared = |offset: DVec3| offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
        let longest = rest_shape
            .iter()
            .skip(1)
            .fold(rest_shape[0], |longest, &offset| if squared(offset) > squared(longest) { offset } else { longest });
        let axis = normalized(longest);

        rest_shape.iter().all(|&offset| length_of(cross_of(offset, axis)) <= Self::MAX_LINEAR_DEVIATION).then_some(axis)
    }

    fn transported_along_axis(rest_axis: DVec3, rest_shape: &[DVec3], current_shape: &[DVec3], turn: DQuat) -> DQuat {
        let mut shown_axis = DVec3::ZERO;

        for (offset, current) in rest_shape.iter().zip(current_shape) {
            let along = dot_of(*offset, rest_axis);

            shown_axis.x += current.x * along;
            shown_axis.y += current.y * along;
            shown_axis.z += current.z * along;
        }

        let turned_axis = rotated(rest_axis, turn);

        multiplied_turns(turn_between_unit_vectors(turned_axis, normalized(shown_axis)), turn)
    }

    fn nearest_frame(frame_position: f64, frame_count: usize) -> i64 {
        (js_round(frame_position).max(0.0) as i64).min(frame_count as i64 - 1)
    }

    fn shape_of(frame: &[f32], atoms: &[TurningAtom]) -> Vec<DVec3> {
        let points: Vec<DVec3> = atoms
            .iter()
            .map(|atom| {
                let slot = atom.recording_index * 3;

                DVec3::new(f64::from(frame[slot]), f64::from(frame[slot + 1]), f64::from(frame[slot + 2]))
            })
            .collect();
        let center = scaled_down(points.iter().fold(DVec3::ZERO, |sum, &point| sum + point), atoms.len() as f64);

        points.iter().map(|&point| point - center).collect()
    }
}
