use reaction_lab_ui::PathStep;

use crate::arrowhead_direction::ArrowheadDirection;
use crate::diagram_progress::DiagramProgress;
use crate::energy_diagram_labels::EnergyDiagramLabels;
use crate::energy_diagram_paths::EnergyDiagramPaths;
use crate::energy_profile::EnergyProfile;
use crate::energy_scale::EnergyScale;
use crate::label_placement::LabelPlacement;
use crate::reaction_phase_name::ReactionPhaseName;
use crate::reaction_timeline::ReactionTimeline;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EnergyDiagramLayout {
    pub(crate) axis_broken: bool,
    pub(crate) paths: EnergyDiagramPaths,
    pub(crate) labels: EnergyDiagramLabels,
    pub(crate) profile: EnergyProfile,
    timeline: ReactionTimeline,
    width: f64,
    height: f64,
    plot_top: f64,
    plot_bottom: f64,
    enthalpy_arrow_left: f64,
    scale: EnergyScale,
}

impl EnergyDiagramLayout {
    const PLOT_TOP_SHARE: f64 = 0.2;
    const PLOT_BOTTOM_SHARE: f64 = 0.88;
    const ENTHALPY_ARROW_INSET_PIXELS: f64 = 24.0;
    const SHORTEST_LABELED_ARROW_SHARE: f64 = 0.4;
    const PLATEAU_LABEL_SHARE: f64 = 0.14;
    const SAMPLES_PER_RUN: f64 = 180.0;
    const CROSSING_ITERATIONS: usize = 24;
    const ARROWHEAD_HALF_WIDTH: f64 = 4.0;
    const ARROWHEAD_LENGTH: f64 = 7.0;
    const ARROWHEAD_CLEARANCE: f64 = 2.0;
    const AXIS_ABOVE_PLOT_PIXELS: f64 = 12.0;
    const GUIDE_ABOVE_PLOT_PIXELS: f64 = 6.0;
    const LEVEL_PAST_ARROW_PIXELS: f64 = 10.0;
    pub(crate) const MARKER_GUIDE_GAP_PIXELS: f64 = 6.0;
    const ON_LEVEL_PIXELS: f64 = 0.5;

    pub(crate) fn new(profile: EnergyProfile, timeline: ReactionTimeline, width: f64, height: f64) -> Self {
        let plot_top = Self::PLOT_TOP_SHARE * height;
        let plot_bottom = Self::PLOT_BOTTOM_SHARE * height;
        let scale = EnergyScale::of(
            profile.enthalpy_kilojoules_per_mole,
            profile.activation_kilojoules_per_mole,
            plot_top,
            plot_bottom,
        );
        let mut layout = Self {
            axis_broken: scale.break_energy.is_some(),
            paths: EnergyDiagramPaths::default(),
            labels: EnergyDiagramLabels {
                reactants: LabelPlacement { left_share: 0.0, top_share: 0.0 },
                reactants_below_level: false,
                products: LabelPlacement { left_share: 0.0, top_share: 0.0 },
                peak: LabelPlacement { left_share: 0.0, top_share: 0.0 },
                enthalpy: LabelPlacement { left_share: 0.0, top_share: 0.0 },
                enthalpy_beside_arrow: false,
                bonds_break: LabelPlacement { left_share: 0.0, top_share: 0.0 },
                bonds_form: LabelPlacement { left_share: 0.0, top_share: 0.0 },
            },
            profile,
            timeline,
            width,
            height,
            plot_top,
            plot_bottom,
            enthalpy_arrow_left: width - Self::ENTHALPY_ARROW_INSET_PIXELS,
            scale,
        };

        layout.paths = layout.paths_of();
        layout.labels = layout.labels_of();

        layout
    }

    pub(crate) fn progress_at(&self, seconds: f64) -> DiagramProgress {
        let (marker_left, marker_top) = self.offset_at(seconds);
        let off_levels = (marker_top - self.reactant_top()).abs().min((marker_top - self.product_top()).abs())
            > Self::ON_LEVEL_PIXELS;

        DiagramProgress {
            marker_left,
            marker_top,
            marker_guide_shown: off_levels && marker_top + Self::MARKER_GUIDE_GAP_PIXELS < self.plot_bottom,
            guide_bottom: self.plot_bottom,
        }
    }

    pub(crate) fn left_of(&self, seconds: f64) -> f64 {
        (seconds / self.timeline.duration_seconds) * self.width
    }

    pub(crate) fn traveled_curves(&self) -> (Vec<PathStep>, Vec<PathStep>) {
        (self.paths.catalog_curve.clone(), self.paths.missing_barrier_curve.clone())
    }

    fn offset_at(&self, seconds: f64) -> (f64, f64) {
        (self.left_of(seconds), self.scale.top_of(self.profile.energy_at(seconds)))
    }

    fn paths_of(&self) -> EnergyDiagramPaths {
        let EnergyProfile { rise_seconds, settle_seconds, activation_kilojoules_per_mole, .. } = self.profile;
        let duration_seconds = self.timeline.duration_seconds;
        let axis_bottom = self.plot_bottom + 0.5;
        let mut axis_heads =
            Self::arrowhead(0.5, self.plot_top - Self::AXIS_ABOVE_PLOT_PIXELS - 2.0, ArrowheadDirection::Up);

        axis_heads.extend(Self::arrowhead(self.width, axis_bottom, ArrowheadDirection::Right));

        EnergyDiagramPaths {
            axes: vec![
                Self::move_to(0.5, self.plot_top - Self::AXIS_ABOVE_PLOT_PIXELS),
                Self::line_to(0.5, axis_bottom),
                Self::line_to(self.width, axis_bottom),
            ],
            axis_heads,
            phase_guides: self.timeline.phases[1..]
                .iter()
                .flat_map(|phase| self.guide_path(self.left_of(phase.start_seconds)))
                .collect(),
            reactant_level: self.reactant_level_path(),
            catalog_curve: match activation_kilojoules_per_mole {
                Some(_) => self.curve_path(0.0, duration_seconds),
                None => {
                    let mut steps = self.curve_path(0.0, rise_seconds);

                    steps.extend(self.curve_path(settle_seconds, duration_seconds));

                    steps
                }
            },
            missing_barrier_curve: if activation_kilojoules_per_mole.is_some() {
                Vec::new()
            } else {
                self.curve_path(rise_seconds, settle_seconds)
            },
            activation_arrow: activation_kilojoules_per_mole
                .filter(|activation| *activation > 0.0)
                .map(|activation| self.activation_arrow_path(activation))
                .unwrap_or_default(),
            enthalpy_arrow: if self.profile.enthalpy_kilojoules_per_mole == 0.0 {
                Vec::new()
            } else {
                self.enthalpy_arrow_path()
            },
            break_marks: self.break_marks_path(),
        }
    }

    fn labels_of(&self) -> EnergyDiagramLabels {
        let EnergyProfile {
            rise_seconds,
            peak_seconds,
            settle_seconds,
            activation_kilojoules_per_mole,
            enthalpy_kilojoules_per_mole,
        } = self.profile;
        let bonds_break = self.timeline.phase(ReactionPhaseName::BondsBreak);
        let bonds_form = self.timeline.phase(ReactionPhaseName::BondsForm);
        let reactant_top = self.reactant_top();
        let product_top = self.product_top();
        let peak_label_seconds =
            if activation_kilojoules_per_mole.is_none() { (rise_seconds + settle_seconds) / 2.0 } else { peak_seconds };
        let enthalpy_beside_arrow = enthalpy_kilojoules_per_mole > 0.0
            || product_top - reactant_top >= Self::SHORTEST_LABELED_ARROW_SHARE * self.height;
        let enthalpy_top = if enthalpy_beside_arrow {
            (reactant_top + product_top) / 2.0
        } else {
            reactant_top.min(product_top - Self::PLATEAU_LABEL_SHARE * self.height)
        };

        EnergyDiagramLabels {
            reactants: self.placement_of(0.0, reactant_top),
            reactants_below_level: reactant_top <= self.plot_top,
            products: self.placement_of(self.left_of(settle_seconds), product_top),
            peak: self.placement_of(self.left_of(peak_label_seconds), self.plot_top),
            enthalpy: self.placement_of(self.enthalpy_arrow_left, enthalpy_top),
            enthalpy_beside_arrow,
            bonds_break: self
                .placement_of(self.left_of((bonds_break.start_seconds + bonds_break.end_seconds) / 2.0), self.height),
            bonds_form: self
                .placement_of(self.left_of((bonds_form.start_seconds + bonds_form.end_seconds) / 2.0), self.height),
        }
    }

    fn placement_of(&self, left: f64, top: f64) -> LabelPlacement {
        LabelPlacement { left_share: (left / self.width) as f32, top_share: (top / self.height) as f32 }
    }

    fn reactant_top(&self) -> f64 {
        self.scale.top_of(0.0)
    }

    fn product_top(&self) -> f64 {
        self.scale.top_of(self.profile.enthalpy_kilojoules_per_mole)
    }

    fn reactant_level_path(&self) -> Vec<PathStep> {
        let top = self.reactant_top();
        let from_rise = self.left_of(self.profile.rise_seconds);
        let past_arrow = self.enthalpy_arrow_left + Self::LEVEL_PAST_ARROW_PIXELS;
        let product_drop_pixels = self.product_top() - top;
        let products_label_crosses_level =
            product_drop_pixels > 0.0 && product_drop_pixels < Self::PLATEAU_LABEL_SHARE * self.height;

        if products_label_crosses_level {
            return vec![
                Self::move_to(from_rise, top),
                Self::line_to(self.left_of(self.profile.settle_seconds), top),
                Self::move_to(self.enthalpy_arrow_left - Self::LEVEL_PAST_ARROW_PIXELS, top),
                Self::line_to(past_arrow, top),
            ];
        }

        vec![Self::move_to(from_rise, top), Self::line_to(past_arrow, top)]
    }

    fn guide_path(&self, left: f64) -> Vec<PathStep> {
        vec![Self::move_to(left, self.plot_top - Self::GUIDE_ABOVE_PLOT_PIXELS), Self::line_to(left, self.plot_bottom)]
    }

    fn curve_path(&self, from_seconds: f64, to_seconds: f64) -> Vec<PathStep> {
        if to_seconds <= from_seconds {
            return Vec::new();
        }

        let samples = (((to_seconds - from_seconds) / self.timeline.duration_seconds) * Self::SAMPLES_PER_RUN)
            .ceil()
            .max(2.0) as usize;

        (0..=samples)
            .map(|sample| {
                let (left, top) =
                    self.offset_at(from_seconds + ((to_seconds - from_seconds) * sample as f64) / samples as f64);

                if sample == 0 { Self::move_to(left, top) } else { Self::line_to(left, top) }
            })
            .collect()
    }

    fn activation_arrow_path(&self, activation: f64) -> Vec<PathStep> {
        let left = self.left_of(self.profile.peak_seconds);

        Self::vertical_arrow(
            (left, self.reactant_top() - 1.0),
            (left, self.scale.top_of(activation) + Self::ARROWHEAD_CLEARANCE),
        )
    }

    fn enthalpy_arrow_path(&self) -> Vec<PathStep> {
        let left = self.enthalpy_arrow_left;
        let clearance = if self.profile.enthalpy_kilojoules_per_mole < 0.0 {
            -Self::ARROWHEAD_CLEARANCE
        } else {
            Self::ARROWHEAD_CLEARANCE
        };

        Self::vertical_arrow((left, self.reactant_top()), (left, self.product_top() + clearance))
    }

    fn break_marks_path(&self) -> Vec<PathStep> {
        let Some(break_energy) = self.scale.break_energy else {
            return Vec::new();
        };
        let gap_middle = self.scale.break_top + EnergyScale::BREAK_GAP_PIXELS / 2.0;

        [1.0, self.left_of(self.descent_seconds_at(break_energy)), self.enthalpy_arrow_left]
            .into_iter()
            .flat_map(|left| {
                [-2.5, 2.5].into_iter().flat_map(move |shift| {
                    [
                        Self::move_to(left - 5.0, gap_middle + shift + 3.0),
                        Self::line_to(left + 5.0, gap_middle + shift - 3.0),
                    ]
                })
            })
            .collect()
    }

    fn descent_seconds_at(&self, kilojoules_per_mole: f64) -> f64 {
        let mut earlier_seconds = self.profile.peak_seconds;
        let mut later_seconds = self.profile.settle_seconds;

        for _ in 0..Self::CROSSING_ITERATIONS {
            let middle_seconds = (earlier_seconds + later_seconds) / 2.0;

            if self.profile.energy_at(middle_seconds) > kilojoules_per_mole {
                earlier_seconds = middle_seconds;
            } else {
                later_seconds = middle_seconds;
            }
        }

        (earlier_seconds + later_seconds) / 2.0
    }

    fn vertical_arrow(tail: (f64, f64), tip: (f64, f64)) -> Vec<PathStep> {
        let points_up = tip.1 < tail.1;
        let head_base_top = tip.1 + if points_up { Self::ARROWHEAD_LENGTH } else { -Self::ARROWHEAD_LENGTH };
        let has_shaft = if points_up { tail.1 > head_base_top } else { tail.1 < head_base_top };
        let mut steps = if has_shaft {
            vec![Self::move_to(tail.0, tail.1), Self::line_to(tip.0, head_base_top)]
        } else {
            Vec::new()
        };

        steps.extend(Self::arrowhead(
            tip.0,
            tip.1,
            if points_up { ArrowheadDirection::Up } else { ArrowheadDirection::Down },
        ));

        steps
    }

    fn arrowhead(left: f64, top: f64, direction: ArrowheadDirection) -> Vec<PathStep> {
        let (half_width, length) = (Self::ARROWHEAD_HALF_WIDTH, Self::ARROWHEAD_LENGTH);

        match direction {
            ArrowheadDirection::Right => vec![
                Self::move_to(left - length, top - half_width),
                Self::line_to(left, top),
                Self::line_to(left - length, top + half_width),
                PathStep::Close,
            ],
            ArrowheadDirection::Up | ArrowheadDirection::Down => {
                let base_top = top + if direction == ArrowheadDirection::Up { length } else { -length };

                vec![
                    Self::move_to(left - half_width, base_top),
                    Self::line_to(left, top),
                    Self::line_to(left + half_width, base_top),
                    PathStep::Close,
                ]
            }
        }
    }

    fn move_to(left: f64, top: f64) -> PathStep {
        PathStep::MoveTo { left: Self::tenth(left), top: Self::tenth(top) }
    }

    fn line_to(left: f64, top: f64) -> PathStep {
        PathStep::LineTo { left: Self::tenth(left), top: Self::tenth(top) }
    }

    fn tenth(value: f64) -> f32 {
        ((value * 10.0).round() / 10.0) as f32
    }
}
