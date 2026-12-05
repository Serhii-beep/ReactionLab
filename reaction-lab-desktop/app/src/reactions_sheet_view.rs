use reaction_lab_render::ActivationSource;
use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::AlignItems;
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, IconName, Paint, TextBlock};

use crate::answer_failure::AnswerFailure;
use crate::badge_tone::BadgeTone;
use crate::badge_view::BadgeView;
use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::chem_equation_view::ChemEquationView;
use crate::chem_formula_view::ChemFormulaView;
use crate::conditions_format::ConditionsFormat;
use crate::conditions_verdict::ConditionsVerdict;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::empty_state_view::EmptyStateView;
use crate::equilibrium_lean::EquilibriumLean;
use crate::lab::Lab;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::predicted_reactions_view::PredictedReactionsView;
use crate::scored_reaction::ScoredReaction;
use crate::sheet_view::SheetView;
use crate::shell_style::ShellStyle;

pub(crate) struct ReactionsSheetView;

impl ReactionsSheetView {
    const SKELETON_ROWS: usize = 3;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("reactions")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, window_height: f32) -> Element<LabMessage> {
        let colors = &style.colors;
        let scored = lab.scored_reactions();
        let mut body = Element::container()
            .column()
            .gap(DesignTokens::SPACE_3)
            .max_height((window_height * 0.42).floor())
            .key(Self::key().child("body"))
            .scroll_vertically()
            .scroll_gutter(ShellStyle::SCROLLBAR_GUTTER);

        body = if lab.workspace.is_empty() {
            body.child(EmptyStateView::build(
                style,
                IconName::ArrowRightLeft,
                false,
                &lab.text("lab.reactions.benchEmpty"),
                None,
                Vec::new(),
            ))
        } else if lab.reactions.is_loading() && scored.is_empty() {
            body.child(Element::container().auto_fill_columns(320.0).gap(DesignTokens::SPACE_2).children(
                (0..Self::SKELETON_ROWS).map(|_| {
                    Element::container().height(64.0).background(colors.surface_hover).radius(DesignTokens::RADIUS_SM)
                }),
            ))
        } else if matches!(lab.reactions.failure(), Some(failure) if failure != AnswerFailure::Rejected) {
            body.child(EmptyStateView::build(
                style,
                IconName::TriangleAlert,
                true,
                &lab.text("lab.reactions.failed"),
                Some(&lab.text("lab.reactions.failedDetail")),
                vec![Buttons::text(
                    style,
                    Self::key().child("retry"),
                    ButtonVariant::Primary,
                    ControlSize::Medium,
                    &lab.text("lab.reactions.retry"),
                    None,
                    LabMessage::RetryReactions,
                )],
            ))
        } else if scored.is_empty() {
            body.child(EmptyStateView::build(
                style,
                IconName::Search,
                false,
                &lab.text("lab.reactions.none"),
                None,
                Vec::new(),
            ))
        } else {
            let ready = lab.ready_count();

            body.child(Element::text(TextBlock::plain(
                lab.format("lab.reactions.summary", &[("count", scored.len().into()), ("ready", ready.into())]),
                style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary),
            )))
            .child(
                Element::container()
                    .auto_fill_columns(320.0)
                    .gap(DesignTokens::SPACE_2)
                    .role(Role::List)
                    .children(scored.iter().map(|entry| Self::card(style, lab, entry))),
            )
        };

        if !lab.workspace.is_empty() {
            body = body.child(PredictedReactionsView::build(style, lab));
        }

        SheetView::bottom(
            style,
            Self::key(),
            &lab.text("lab.reactions.label"),
            &lab.text("lab.reactions.close"),
            LabMessage::CloseReactions,
            body,
        )
    }

    fn card(style: &ShellStyle, lab: &Lab, entry: &ScoredReaction) -> Element<LabMessage> {
        let colors = &style.colors;
        let reaction = &entry.reaction;
        let verdict = lab.analysis.verdict_of(&reaction.id, lab.conditions);
        let blocked = verdict.is_none_or(|verdict| verdict.blocks_run);
        let ready = entry.readiness.runnable && !blocked;
        let card_key = Self::key().child("card").child(&reaction.id);
        let conditions = Self::conditions_line(style, lab, verdict.as_ref());
        let mut foot = Element::container().row().wrapping().center_items().gap(DesignTokens::SPACE_2).fill_width();

        foot = if entry.readiness.runnable {
            let status = match &verdict {
                None => Some(BadgeView::text(style, BadgeTone::Neutral, &lab.text("lab.reactions.checking"))),
                Some(verdict) => match verdict.fix {
                    Some(fix) => Some(Buttons::text(
                        style,
                        card_key.child("fix"),
                        ButtonVariant::Secondary,
                        ControlSize::Small,
                        &lab.format(
                            &format!("lab.reactions.fix.{}", fix.kind.key()),
                            &[("celsius", LabConditions::celsius_of(fix.kelvin).into())],
                        ),
                        Some(IconName::Thermometer),
                        LabMessage::ApplyFix(fix),
                    )),
                    None if !verdict.blocks_run => {
                        Some(BadgeView::text(style, BadgeTone::Success, &lab.text("lab.reactions.ready")))
                    }
                    None => None,
                },
            };

            foot.maybe(status).child(
                Buttons::disabled_when(
                    Buttons::text(
                        style,
                        card_key.child("run"),
                        ButtonVariant::Primary,
                        ControlSize::Small,
                        &lab.text("lab.reactions.run"),
                        Some(IconName::Play),
                        LabMessage::RunReaction(reaction.id.clone()),
                    ),
                    lab.run_active() || blocked,
                )
                .margin_left_auto(),
            )
        } else {
            let needs = Element::container()
                .row()
                .wrapping()
                .center_items()
                .gap(DesignTokens::SPACE_1)
                .child(Element::text(
                    TextBlock::plain(
                        lab.text("lab.reactions.needs"),
                        style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary),
                    )
                    .single_line(),
                ))
                .children(entry.readiness.missing.iter().map(|missing| {
                    BadgeView::frame(style, BadgeTone::Warning)
                        .child(Element::text(
                            TextBlock::plain(
                                format!("{}\u{d7}", missing.required - missing.available),
                                BadgeView::text_style(style),
                            )
                            .single_line(),
                        ))
                        .child(ChemFormulaView::build(style, &missing.formula, 0, None, BadgeView::text_style(style)))
                }));
            let stocking = lab.stocking_reaction_id.is_some();

            foot.child(needs).maybe((!entry.readiness.missing.is_empty()).then(|| {
                Buttons::disabled_when(
                    Buttons::text(
                        style,
                        card_key.child("add-missing"),
                        ButtonVariant::Primary,
                        ControlSize::Small,
                        &lab.text("lab.reactions.addMissing"),
                        None,
                        LabMessage::AddMissing(reaction.id.clone()),
                    ),
                    stocking,
                )
                .margin_left_auto()
            }))
        };

        foot = foot.child(Buttons::icon(
            style,
            card_key.child("conditions"),
            ControlSize::Small,
            IconName::Thermometer,
            &lab.format("lab.reactions.conditions", &[("name", reaction.name.clone().into())]),
            LabMessage::StudyConditions(reaction.id.clone()),
        ));

        Element::container()
            .key(card_key)
            .column()
            .align_items(AlignItems::FLEX_START)
            .gap(DesignTokens::SPACE_2)
            .padding(DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.surface_raised)
                    .border(Border::all(1.0, if ready { colors.success } else { colors.border_subtle }))
                    .radius(DesignTokens::RADIUS_MD),
            )
            .role(Role::ListItem)
            .label(reaction.name.clone())
            .child(ChemEquationView::build(
                style,
                reaction,
                reaction.is_reversible
                    || verdict.is_some_and(|verdict| verdict.lean == Some(EquilibriumLean::Equilibrium)),
                &lab.text("lab.reactions.yields"),
                style.sans(DesignTokens::TEXT_MD, 1.5),
            ))
            .maybe(conditions)
            .child(foot)
    }

    fn conditions_line(
        style: &ShellStyle,
        lab: &Lab,
        verdict: Option<&ConditionsVerdict>,
    ) -> Option<Element<LabMessage>> {
        let verdict = verdict?;
        let language = lab.language();
        let note = if verdict.boils {
            Some(BadgeView::text(style, BadgeTone::Warning, &lab.text("lab.reactions.boils")))
        } else if let Some(source) = verdict.driven_uphill_by {
            let key = if source == ActivationSource::Light { "light" } else { "current" };

            Some(BadgeView::text(style, BadgeTone::Info, &lab.text(&format!("lab.reactions.drivenBy.{key}"))))
        } else {
            match verdict.lean {
                Some(EquilibriumLean::Reactants) => Some(BadgeView::text(
                    style,
                    BadgeTone::Warning,
                    &lab.format("lab.reactions.wontGo", &[("celsius", lab.conditions.celsius().into())]),
                )),
                Some(EquilibriumLean::Equilibrium) => Some(BadgeView::text(
                    style,
                    BadgeTone::Info,
                    &lab.format(
                        "lab.reactions.settles",
                        &[(
                            "percent",
                            DecimalFormat::format(verdict.conversion.unwrap_or(0.0) * 100.0, 0, 0, language).into(),
                        )],
                    ),
                )),
                _ => None,
            }
        };
        let rate = verdict.log10_rate_factor.filter(|_| lab.conditions.kelvin != LabConditions::STANDARD_KELVIN).map(
            |log10| {
                Element::text(
                    TextBlock::plain(
                        lab.format(
                            "lab.reactions.rate",
                            &[("factor", ConditionsFormat::power_of_ten(log10, language).into())],
                        ),
                        style.mono(DesignTokens::TEXT_2XS, 1.5).color(style.colors.text_secondary),
                    )
                    .single_line(),
                )
            },
        );

        if note.is_none() && rate.is_none() {
            return None;
        }

        Some(Element::container().row().wrapping().center_items().gap(DesignTokens::SPACE_2).maybe(note).maybe(rate))
    }
}
