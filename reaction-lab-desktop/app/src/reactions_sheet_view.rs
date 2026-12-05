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
use crate::control_size::ControlSize;
use crate::empty_state_view::EmptyStateView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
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
            .scroll_vertically();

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
            let ready = scored.iter().filter(|entry| entry.readiness.runnable).count();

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
        let ready = entry.readiness.runnable;
        let foot = if ready {
            Element::container()
                .row()
                .wrapping()
                .center_items()
                .gap(DesignTokens::SPACE_2)
                .fill_width()
                .child(BadgeView::text(style, BadgeTone::Success, &lab.text("lab.reactions.ready")))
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

            Element::container()
                .row()
                .wrapping()
                .center_items()
                .gap(DesignTokens::SPACE_2)
                .fill_width()
                .child(needs)
                .maybe((!entry.readiness.missing.is_empty()).then(|| {
                    Buttons::disabled_when(
                        Buttons::text(
                            style,
                            Self::key().child("add-missing").child(&reaction.id),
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

        Element::container()
            .key(Self::key().child("card").child(&reaction.id))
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
                reaction.is_reversible,
                &lab.text("lab.reactions.yields"),
                style.sans(DesignTokens::TEXT_MD, 1.5),
            ))
            .child(foot)
    }
}
