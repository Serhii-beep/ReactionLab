use std::collections::HashMap;

use crate::BondKind;
use crate::bench_layout::BenchLayout;
use crate::dynamics_recording::DynamicsRecording;
use crate::easing::smooth_progress_between;
use crate::measured_bond::MeasuredBond;
use crate::placed_bond::PlacedBond;
use crate::run_bond_sources::RunBondSources;
use crate::three_math::distance_between;
use glam::DVec3;

pub(crate) struct RunBonds {
    breaking: Vec<MeasuredBond>,
    forming: Vec<MeasuredBond>,
    surviving_before_swap: Vec<MeasuredBond>,
    surviving_after_swap: Vec<MeasuredBond>,
    measured_previews: Vec<MeasuredBond>,
    measured_echoes: Vec<MeasuredBond>,
}

impl RunBonds {
    const PAULING_LENGTH: f64 = 0.3;
    const MAX_HIDDEN_ORDER: f64 = 0.12;
    const MIN_SOLID_ORDER: f64 = 0.8;
    const NEVER_SOLID: f64 = f64::INFINITY;
    const PARTIAL_STRENGTH_FLOOR: f64 = 0.3;
    const PARTIAL_STRENGTH_PER_ORDER: f64 = 0.7;
    const SURVIVING_STRENGTH_LEAST: f64 = 0.5;
    const SURVIVING_STRENGTH_MOST: f64 = 1.15;
    const LENGTH_HALF_WIDTH_SECONDS: f64 = 0.09;
    const LENGTH_SAMPLES: usize = 9;
    const BREAK_LEAD_SECONDS: f64 = 0.15;
    const MIN_BOND_LENGTH: f64 = 1e-3;

    pub(crate) fn new(sources: &RunBondSources) -> (Self, Vec<PlacedBond>, Vec<PlacedBond>) {
        let RunBondSources { bond_changes, atom_pairs, reactant_index_by_atom, product_index_by_atom, before, after } =
            *sources;
        let (first_preview, first_echo) = (before.bonds.len(), after.bonds.len());
        let reactant_by_product: HashMap<usize, usize> =
            atom_pairs.iter().map(|pair| (pair.product, pair.reactant)).collect();
        let product_by_reactant: HashMap<usize, usize> =
            atom_pairs.iter().map(|pair| (pair.reactant, pair.product)).collect();
        let preview_mirrors: Vec<(PlacedBond, usize)> = bond_changes
            .forming
            .iter()
            .filter_map(|&index| {
                Self::mirror_of(&after.bonds[index], &reactant_by_product).map(|mirror| (mirror, index))
            })
            .collect();
        let echo_mirrors: Vec<(PlacedBond, usize)> = bond_changes
            .breaking
            .iter()
            .filter_map(|&index| {
                Self::mirror_of(&before.bonds[index], &product_by_reactant).map(|mirror| (mirror, index))
            })
            .collect();
        let run_bonds = Self {
            breaking: bond_changes
                .breaking
                .iter()
                .map(|&index| Self::measured_of(index, &before.bonds[index], before, reactant_index_by_atom))
                .collect(),
            forming: bond_changes
                .forming
                .iter()
                .map(|&index| Self::measured_of(index, &after.bonds[index], after, product_index_by_atom))
                .collect(),
            surviving_before_swap: bond_changes
                .surviving
                .iter()
                .map(|surviving| {
                    Self::measured_of(
                        surviving.reactant,
                        &before.bonds[surviving.reactant],
                        before,
                        reactant_index_by_atom,
                    )
                })
                .collect(),
            surviving_after_swap: bond_changes
                .surviving
                .iter()
                .map(|surviving| {
                    Self::measured_of(surviving.product, &after.bonds[surviving.product], after, product_index_by_atom)
                })
                .collect(),
            measured_previews: preview_mirrors
                .iter()
                .enumerate()
                .map(|(position, (_, original))| {
                    Self::measured_of(first_preview + position, &after.bonds[*original], after, product_index_by_atom)
                })
                .collect(),
            measured_echoes: echo_mirrors
                .iter()
                .enumerate()
                .map(|(position, (_, original))| {
                    Self::measured_of(first_echo + position, &before.bonds[*original], before, reactant_index_by_atom)
                })
                .collect(),
        };

        (
            run_bonds,
            preview_mirrors.into_iter().map(|(mirror, _)| mirror).collect(),
            echo_mirrors.into_iter().map(|(mirror, _)| mirror).collect(),
        )
    }

    pub(crate) fn show_before_swap(&self, layout: &mut BenchLayout, recording: &DynamicsRecording, seconds: f64) {
        let schedule = &recording.schedule;
        let product_weight = schedule.product_weight_at(seconds);
        let break_allowance = smooth_progress_between(
            schedule.bonds_break_start_seconds - Self::BREAK_LEAD_SECONDS,
            schedule.bonds_break_start_seconds,
            seconds,
        );
        let preview_allowance =
            smooth_progress_between(schedule.collision_start_seconds, schedule.collision_end_seconds, seconds);

        for measured in &self.breaking {
            let order = (1.0 - break_allowance * (1.0 - Self::order_of(measured, recording, seconds, 1.0)))
                .min(1.0 - product_weight);

            Self::show_order(&mut layout.bonds[measured.bond], order, Self::MIN_SOLID_ORDER);
        }

        for measured in &self.measured_previews {
            let order = (preview_allowance * Self::order_of(measured, recording, seconds, 0.0)).max(product_weight);

            Self::show_order(&mut layout.bonds[measured.bond], order, Self::NEVER_SOLID);
        }

        for measured in &self.surviving_before_swap {
            Self::show_stretch(layout, measured);
        }
    }

    pub(crate) fn show_after_swap(&self, layout: &mut BenchLayout, recording: &DynamicsRecording, seconds: f64) {
        let product_weight = recording.schedule.product_weight_at(seconds);

        for measured in &self.forming {
            let order = Self::order_of(measured, recording, seconds, 0.0).max(product_weight);

            Self::show_order(&mut layout.bonds[measured.bond], order, Self::MIN_SOLID_ORDER);
        }

        for measured in &self.measured_echoes {
            let order = Self::order_of(measured, recording, seconds, 1.0).min(1.0 - product_weight);

            Self::show_order(&mut layout.bonds[measured.bond], order, Self::NEVER_SOLID);
        }

        for measured in &self.surviving_after_swap {
            Self::show_stretch(layout, measured);
        }
    }

    fn order_of(
        measured: &MeasuredBond,
        recording: &DynamicsRecording,
        seconds: f64,
        order_outside_recording: f64,
    ) -> f64 {
        let (Some(from), Some(to)) = (measured.from_recording_index, measured.to_recording_index) else {
            return order_outside_recording;
        };
        let mut length_sum = 0.0;

        for sample in 0..Self::LENGTH_SAMPLES {
            let offset =
                Self::LENGTH_HALF_WIDTH_SECONDS * ((2.0 * sample as f64) / (Self::LENGTH_SAMPLES - 1) as f64 - 1.0);

            length_sum += distance_between(
                recording.position_at(from, seconds + offset),
                recording.position_at(to, seconds + offset),
            );
        }

        ((measured.rest_length - length_sum / Self::LENGTH_SAMPLES as f64) / Self::PAULING_LENGTH).exp().min(1.0)
    }

    fn show_order(bond: &mut PlacedBond, order: f64, min_solid_order: f64) {
        bond.partial = order > Self::MAX_HIDDEN_ORDER && order < min_solid_order;
        bond.strength = if order <= Self::MAX_HIDDEN_ORDER {
            0.0
        } else if bond.partial {
            Self::PARTIAL_STRENGTH_FLOOR + Self::PARTIAL_STRENGTH_PER_ORDER * order
        } else {
            1.0
        };
    }

    fn show_stretch(layout: &mut BenchLayout, measured: &MeasuredBond) {
        let bond = &layout.bonds[measured.bond];
        let length = distance_between(layout.atoms[bond.from].position, layout.atoms[bond.to].position)
            .max(Self::MIN_BOND_LENGTH);
        let bond = &mut layout.bonds[measured.bond];

        bond.partial = false;
        bond.strength =
            (measured.rest_length / length).sqrt().clamp(Self::SURVIVING_STRENGTH_LEAST, Self::SURVIVING_STRENGTH_MOST);
    }

    fn mirror_of(bond: &PlacedBond, partner_by_atom: &HashMap<usize, usize>) -> Option<PlacedBond> {
        let covalent = matches!(bond.kind, BondKind::Single | BondKind::Double | BondKind::Triple | BondKind::Aromatic);
        let from = *partner_by_atom.get(&bond.from)?;
        let to = *partner_by_atom.get(&bond.to)?;

        covalent.then_some(PlacedBond {
            from,
            to,
            kind: bond.kind,
            side_point: DVec3::ZERO,
            strength: 0.0,
            partial: false,
        })
    }

    fn measured_of(
        shown: usize,
        resting: &PlacedBond,
        layout: &BenchLayout,
        index_by_atom: &[Option<usize>],
    ) -> MeasuredBond {
        MeasuredBond {
            bond: shown,
            from_recording_index: index_by_atom[resting.from],
            to_recording_index: index_by_atom[resting.to],
            rest_length: distance_between(layout.atoms[resting.from].position, layout.atoms[resting.to].position),
        }
    }
}
