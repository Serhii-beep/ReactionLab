use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::AlignItems;
use reaction_lab_ui::{
    Border, DesignTokens, Drawing, DrawingShape, Element, ElementKey, Paint, PathStep, Rgba, ShapeStroke,
    TextAlignment, TextBlock, UiRect,
};

use crate::chem_equation_view::ChemEquationView;
use crate::dashed_outline_view::DashedOutlineView;
use crate::decimal_format::DecimalFormat;
use crate::energy_diagram_layout::EnergyDiagramLayout;
use crate::energy_profile::EnergyProfile;
use crate::equation_term::EquationTerm;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::label_placement::LabelPlacement;
use crate::shell_style::ShellStyle;

pub(crate) struct EnergyDiagramView;

impl EnergyDiagramView {
    pub(crate) const HEIGHT: f32 = 150.0;
    const BLEED: f32 = 4.0;
    const HALO_RADIUS: f32 = 10.0;
    const HALO_OPACITY: f32 = 0.18;
    const MARKER_RADIUS: f32 = 6.0;
    const MARKER_STROKE: f32 = 2.0;
    const GUIDE_OPACITY: f32 = 0.6;
    const LEVEL_OPACITY: f32 = 0.7;
    const EMPTY_MAX_WIDTH: f32 = 384.0;

    pub(crate) fn plot_key() -> ElementKey {
        ElementKey::named("energy-plot")
    }

    pub(crate) fn build(
        style: &ShellStyle,
        lab: &Lab,
        profile: Option<EnergyProfile>,
        plot: Option<UiRect>,
        thumb: f32,
    ) -> Element<LabMessage> {
        let Some(profile) = profile else {
            return Self::empty(style, lab);
        };
        let host = Element::container().height(Self::HEIGHT);
        let plot_element =
            Element::container().key(Self::plot_key()).fill_height().margin_sides(0.0, thumb / 2.0, 0.0, thumb / 2.0);
        let Some(plot) = plot.filter(|plot| plot.width > 0.0 && plot.height > 0.0) else {
            return host.child(plot_element);
        };
        let layout = EnergyDiagramLayout::new(profile, lab.run.timeline, f64::from(plot.width), f64::from(plot.height));

        host.child(
            plot_element
                .role(Role::Image)
                .label(Self::description(lab, &profile))
                .child(Self::base_drawing(style, &layout, plot))
                .children(Self::progress(style, lab, &layout, plot))
                .child(Self::labels(style, lab, &layout, &profile).access_hidden()),
        )
    }

    fn base_drawing(style: &ShellStyle, layout: &EnergyDiagramLayout, plot: UiRect) -> Element<LabMessage> {
        let colors = &style.colors;
        let paths = &layout.paths;
        let tone = Self::tone_of(style, &layout.profile);
        let level = colors.text_tertiary.with_alpha(colors.text_tertiary.alpha * Self::LEVEL_OPACITY);
        let shapes = vec![
            DrawingShape::stroked(
                paths.phase_guides.clone(),
                ShapeStroke::new(colors.border_default, 1.0).dashed(&[2.0, 4.0]),
            ),
            DrawingShape::stroked(paths.axes.clone(), ShapeStroke::new(colors.border_strong, 1.0)),
            DrawingShape::filled(paths.axis_heads.clone(), colors.border_strong),
            DrawingShape::stroked(paths.reactant_level.clone(), ShapeStroke::new(level, 1.0).dashed(&[3.0, 3.0])),
            DrawingShape::stroked(paths.catalog_curve.clone(), ShapeStroke::new(colors.border_strong, 2.0).rounded()),
            DrawingShape::stroked(
                paths.missing_barrier_curve.clone(),
                ShapeStroke::new(colors.border_strong, 2.0).rounded().dashed(&[2.0, 5.0]),
            ),
            DrawingShape {
                steps: paths.activation_arrow.clone(),
                fill: Some(colors.text_secondary),
                stroke: Some(ShapeStroke::new(colors.text_secondary, 1.25)),
                clip: None,
            },
            DrawingShape {
                steps: paths.enthalpy_arrow.clone(),
                fill: Some(tone),
                stroke: Some(ShapeStroke::new(tone, 1.75)),
                clip: None,
            },
            DrawingShape::stroked(paths.break_marks.clone(), ShapeStroke::new(colors.text_secondary, 1.5)),
        ];

        Element::drawing(Drawing::new(plot.width, plot.height, Self::without_empty(shapes)).with_bleed(Self::BLEED))
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    }

    fn progress(style: &ShellStyle, lab: &Lab, layout: &EnergyDiagramLayout, plot: UiRect) -> Vec<Element<LabMessage>> {
        let colors = &style.colors;
        let progress = layout.progress_at(lab.run.elapsed_seconds);
        let marker_left = progress.marker_left as f32;
        let marker_top = progress.marker_top as f32;
        let (catalog, missing) = layout.traveled_curves();
        let traveled = Drawing::new(
            plot.width,
            plot.height,
            Self::without_empty(vec![
                DrawingShape::stroked(catalog, ShapeStroke::new(colors.accent, 2.5).rounded()),
                DrawingShape::stroked(missing, ShapeStroke::new(colors.accent, 2.5).rounded().dashed(&[2.0, 5.0])),
            ]),
        );
        let traveled_clip = Element::container()
            .absolute()
            .inset(Some(-Self::BLEED), None, Some(-Self::BLEED), Some(-Self::BLEED))
            .width((marker_left + Self::BLEED).max(0.0))
            .clip()
            .child(
                Element::drawing(traveled)
                    .absolute()
                    .inset(Some(Self::BLEED), None, None, Some(Self::BLEED))
                    .size(plot.width, plot.height),
            );
        let guide_top = marker_top + EnergyDiagramLayout::MARKER_GUIDE_GAP_PIXELS as f32;
        let guide_height = (progress.guide_bottom as f32 - guide_top).max(0.0);
        let guide = Element::container()
            .absolute()
            .inset(Some(guide_top), None, None, Some(marker_left - 0.5))
            .size(1.0, guide_height)
            .clip()
            .opacity(if progress.marker_guide_shown { Self::GUIDE_OPACITY } else { 0.0 })
            .transition(style.quick())
            .child(
                Element::drawing(Drawing::new(
                    1.0,
                    plot.height,
                    vec![DrawingShape::stroked(
                        vec![
                            PathStep::MoveTo { left: 0.5, top: 0.0 },
                            PathStep::LineTo { left: 0.5, top: plot.height },
                        ],
                        ShapeStroke::new(colors.accent, 1.0).dashed(&[2.0, 3.0]),
                    )],
                ))
                .absolute()
                .inset(Some(0.0), None, None, Some(0.0))
                .size(1.0, plot.height),
            );
        let halo = Element::container()
            .absolute()
            .inset(Some(marker_top - Self::HALO_RADIUS), None, None, Some(marker_left - Self::HALO_RADIUS))
            .size(2.0 * Self::HALO_RADIUS, 2.0 * Self::HALO_RADIUS)
            .background(colors.accent.with_alpha(colors.accent.alpha * Self::HALO_OPACITY))
            .radius(DesignTokens::RADIUS_FULL);
        let marker = Element::container()
            .absolute()
            .inset(Some(marker_top - Self::MARKER_RADIUS), None, None, Some(marker_left - Self::MARKER_RADIUS))
            .size(2.0 * Self::MARKER_RADIUS, 2.0 * Self::MARKER_RADIUS)
            .paint(
                Paint::default()
                    .background(colors.accent)
                    .border(Border::all(Self::MARKER_STROKE, colors.surface_raised))
                    .radius(DesignTokens::RADIUS_FULL),
            );

        vec![traveled_clip, guide, halo, marker]
    }

    fn labels(
        style: &ShellStyle,
        lab: &Lab,
        layout: &EnergyDiagramLayout,
        profile: &EnergyProfile,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let small = style.sans(DesignTokens::TEXT_2XS, 1.5);
        let value_style = style.mono(DesignTokens::TEXT_2XS, 1.5).tabular();
        let tone = Self::tone_of(style, profile);
        let labels = &layout.labels;
        let terms = |reaction_terms: Vec<EquationTerm>| {
            reaction_terms.into_iter().map(|term| EquationTerm { state: None, ..term }).collect::<Vec<_>>()
        };
        let reaction = lab.run.reaction.clone();
        let (reactants, products) = match &reaction {
            Some(reaction) => (
                terms(ChemEquationView::terms(reaction, crate::participant_role::ParticipantRole::Reactant)),
                terms(ChemEquationView::terms(reaction, crate::participant_role::ParticipantRole::Product)),
            ),
            None => (Vec::new(), Vec::new()),
        };
        let plateau_text = style.sans(DesignTokens::TEXT_XS, 1.5).weight(500).color(colors.text_primary);
        let plateau = |items: &[EquationTerm], placement: LabelPlacement, below: bool| {
            Self::placed(placement)
                .row()
                .align_items(AlignItems::BASELINE)
                .gap(DesignTokens::SPACE_1)
                .margin_sides(
                    if below { DesignTokens::SPACE_0_5 } else { -DesignTokens::SPACE_0_5 },
                    0.0,
                    0.0,
                    DesignTokens::SPACE_2,
                )
                .shift_by_own_size(0.0, if below { 0.0 } else { -1.0 })
                .children(ChemEquationView::side(style, items, plateau_text))
        };
        let shown_enthalpy = profile.enthalpy_kilojoules_per_mole.abs();
        let sign = if profile.enthalpy_kilojoules_per_mole < 0.0 { "-" } else { "+" };
        let peak = match profile.activation_kilojoules_per_mole {
            None => Self::placed(labels.peak).child(Element::text(
                TextBlock::plain(lab.text("lab.run.diagram.noBarrier"), small.color(colors.text_tertiary))
                    .single_line(),
            )),
            Some(activation) => Self::placed(labels.peak)
                .column()
                .center_items()
                .child(Element::text(
                    TextBlock::plain(lab.text("lab.run.diagram.transitionState"), small.color(colors.text_tertiary))
                        .single_line(),
                ))
                .child(Element::text(
                    TextBlock::plain(
                        lab.format(
                            "lab.run.diagram.activation",
                            &[("value", DecimalFormat::format(activation, 0, 1, language).into())],
                        ),
                        value_style.color(colors.text_secondary),
                    )
                    .single_line(),
                )),
        }
        .margin_sides(-DesignTokens::SPACE_1, 0.0, 0.0, 0.0)
        .shift_by_own_size(-0.5, -1.0);
        let lowest_barrier = profile.activation_kilojoules_per_mole == Some(profile.enthalpy_kilojoules_per_mole);
        let enthalpy = Self::placed(labels.enthalpy)
            .column()
            .align_items(AlignItems::FLEX_END)
            .margin_sides(
                if labels.enthalpy_beside_arrow { 0.0 } else { -DesignTokens::SPACE_0_5 },
                0.0,
                0.0,
                -DesignTokens::SPACE_2,
            )
            .shift_by_own_size(-1.0, if labels.enthalpy_beside_arrow { -0.5 } else { -1.0 })
            .child(Element::text(
                TextBlock::plain(
                    lab.format(
                        "lab.run.diagram.enthalpy",
                        &[
                            ("sign", sign.into()),
                            ("value", DecimalFormat::format(shown_enthalpy, 0, 1, language).into()),
                        ],
                    ),
                    value_style.weight(500).color(tone),
                )
                .single_line(),
            ))
            .maybe(lowest_barrier.then(|| {
                Element::text(
                    TextBlock::plain(
                        lab.text("lab.run.diagram.lowestBarrier"),
                        small.weight(500).color(colors.text_tertiary),
                    )
                    .aligned(TextAlignment::End)
                    .single_line(),
                )
            }));
        let axis_title = |text: String| {
            Element::text(
                TextBlock::plain(
                    text.to_uppercase(),
                    small.color(colors.text_tertiary).letter_spacing(DesignTokens::TRACKING_WIDE),
                )
                .single_line(),
            )
        };
        let phase = |key: &str, placement: LabelPlacement| {
            Self::placed(placement)
                .shift_by_own_size(-0.5, -1.0)
                .child(Element::text(TextBlock::plain(lab.text(key), small.color(colors.text_tertiary)).single_line()))
        };

        Element::container()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .pointer_through()
            .child(axis_title(lab.text("lab.run.diagram.energyAxis")).absolute().inset(
                Some(0.0),
                None,
                None,
                Some(DesignTokens::SPACE_1_5),
            ))
            .child(axis_title(lab.text("lab.run.diagram.progressAxis")).absolute().inset(
                None,
                Some(0.0),
                Some(0.0),
                None,
            ))
            .child(plateau(&reactants, labels.reactants, labels.reactants_below_level))
            .child(plateau(&products, labels.products, false))
            .child(peak)
            .child(enthalpy)
            .maybe(layout.axis_broken.then(|| {
                Element::text(
                    TextBlock::plain(lab.text("lab.run.diagram.axisBroken"), small.color(colors.text_tertiary))
                        .single_line(),
                )
                .absolute()
                .inset(Some(0.0), Some(0.0), None, None)
            }))
            .child(phase("lab.run.diagram.bondsBreak", labels.bonds_break))
            .child(phase("lab.run.diagram.bondsForm", labels.bonds_form))
    }

    fn placed(placement: LabelPlacement) -> Element<LabMessage> {
        Element::container().absolute().left_percent(placement.left_share).top_percent(placement.top_share)
    }

    fn empty(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;

        Element::container()
            .height(Self::HEIGHT)
            .column()
            .center_items()
            .centered()
            .gap(DesignTokens::SPACE_1_5)
            .padding_axes(0.0, DesignTokens::SPACE_4)
            .child(DashedOutlineView::build(colors.border_default, DesignTokens::RADIUS_MD))
            .child(Element::text(
                TextBlock::plain(
                    lab.text("lab.run.diagram.emptyHeading"),
                    style.sans(DesignTokens::TEXT_SM, 1.5).weight(500).color(colors.text_secondary),
                )
                .aligned(TextAlignment::Center),
            ))
            .child(
                Element::text(
                    TextBlock::plain(
                        lab.text("lab.run.diagram.emptyDetail"),
                        style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_tertiary),
                    )
                    .aligned(TextAlignment::Center),
                )
                .max_width(Self::EMPTY_MAX_WIDTH),
            )
    }

    fn tone_of(style: &ShellStyle, profile: &EnergyProfile) -> Rgba {
        if profile.enthalpy_kilojoules_per_mole < 0.0 { style.colors.energy_exo } else { style.colors.energy_endo }
    }

    fn without_empty(shapes: Vec<DrawingShape>) -> Vec<DrawingShape> {
        shapes.into_iter().filter(|shape| !shape.steps.is_empty()).collect()
    }

    fn description(lab: &Lab, profile: &EnergyProfile) -> String {
        let language = lab.language();
        let sign = if profile.enthalpy_kilojoules_per_mole < 0.0 { "-" } else { "+" };
        let enthalpy = DecimalFormat::format(profile.enthalpy_kilojoules_per_mole.abs(), 0, 1, language);

        match profile.activation_kilojoules_per_mole {
            None => lab.format(
                "lab.run.diagram.descriptionWithoutBarrier",
                &[("sign", sign.into()), ("enthalpy", enthalpy.into())],
            ),
            Some(activation) => {
                let key = if Some(profile.enthalpy_kilojoules_per_mole) == profile.activation_kilojoules_per_mole {
                    "lab.run.diagram.descriptionWithLowestBarrier"
                } else {
                    "lab.run.diagram.description"
                };

                lab.format(
                    key,
                    &[
                        ("activation", DecimalFormat::format(activation, 0, 1, language).into()),
                        ("sign", sign.into()),
                        ("enthalpy", enthalpy.into()),
                    ],
                )
            }
        }
    }
}
