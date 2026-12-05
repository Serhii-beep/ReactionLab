use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::AlignItems;
use reaction_lab_ui::{Border, DesignTokens, Element, IconMark, IconName, Paint, TextBlock};

use crate::badge_tone::BadgeTone;
use crate::badge_view::BadgeView;
use crate::chem_equation_view::ChemEquationView;
use crate::dashed_outline_view::DashedOutlineView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::predicted_reaction_view::PredictedReactionView;
use crate::shell_style::ShellStyle;
use crate::spinner_view::SpinnerView;

pub(crate) struct PredictedReactionsView;

impl PredictedReactionsView {
    const CARD_MIN_WIDTH: f32 = 320.0;

    pub(crate) fn build(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let prediction = &lab.prediction;
        let views = PredictedReactionView::all(
            &prediction.predicted,
            &lab.scored_reactions().into_iter().map(|scored| scored.reaction).collect::<Vec<_>>(),
        );
        let note = |key: &str| {
            Element::text(TextBlock::plain(
                lab.text(key),
                style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary),
            ))
        };
        let header = Element::container()
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .child(Element::icon(IconMark::new(IconName::Lightbulb, 14.0).color(colors.accent)))
            .child(Element::text(
                TextBlock::plain(
                    lab.text("lab.prediction.heading"),
                    style.sans(DesignTokens::TEXT_MD, 1.5).weight(600).color(colors.text_primary),
                )
                .single_line(),
            ))
            .maybe(prediction.loading.then(|| SpinnerView::small(style, &lab.text("lab.prediction.working"))));
        let body = if prediction.failed {
            note("lab.prediction.failed")
        } else if views.is_empty() && !prediction.loading {
            note("lab.prediction.none")
        } else {
            Element::container()
                .auto_fill_columns(Self::CARD_MIN_WIDTH)
                .gap(DesignTokens::SPACE_3)
                .role(Role::List)
                .children(views.iter().map(|view| Self::card(style, lab, view)))
        };

        Element::container()
            .column()
            .gap(DesignTokens::SPACE_2)
            .padding_sides(DesignTokens::SPACE_4, 0.0, 0.0, 0.0)
            .border_width(1.0, 0.0, 0.0, 0.0)
            .paint(Paint::default().border(Border::top(1.0, colors.border_subtle)))
            .role(Role::Region)
            .label(lab.text("lab.prediction.heading"))
            .child(header)
            .child(note("lab.prediction.explanation"))
            .child(body)
    }

    fn card(style: &ShellStyle, lab: &Lab, view: &PredictedReactionView) -> Element<LabMessage> {
        let colors = &style.colors;
        let estimate = |text: String| {
            Element::text(
                TextBlock::plain(text, style.mono(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary))
                    .single_line(),
            )
        };
        let heat = view.minimum_celsius.map(|celsius| {
            if lab.conditions.celsius() > celsius {
                BadgeView::text(
                    style,
                    BadgeTone::Success,
                    &lab.format("lab.prediction.heated", &[("celsius", celsius.into())]),
                )
            } else {
                BadgeView::text(
                    style,
                    BadgeTone::Warning,
                    &lab.format("lab.prediction.heat", &[("celsius", celsius.into())]),
                )
            }
        });
        let facts = Element::container()
            .row()
            .wrapping()
            .align_items(AlignItems::CENTER)
            .gap(DesignTokens::SPACE_1_5)
            .child(BadgeView::text(
                style,
                view.confidence_tone,
                &lab.format("lab.prediction.confidence", &[("percent", view.confidence_percent.into())]),
            ))
            .maybe(heat)
            .maybe(view.enthalpy_magnitude.map(|kilojoules| {
                estimate(lab.format(
                    "lab.prediction.enthalpy",
                    &[("sign", view.enthalpy_sign.into()), ("kilojoules", kilojoules.into())],
                ))
            }))
            .maybe(view.activation_energy.map(|kilojoules| {
                estimate(lab.format("lab.prediction.activation", &[("kilojoules", kilojoules.into())]))
            }));

        Element::container()
            .column()
            .gap(DesignTokens::SPACE_2)
            .padding(DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(Paint::default().background(colors.surface_raised).radius(DesignTokens::RADIUS_LG))
            .role(Role::ListItem)
            .child(DashedOutlineView::build(colors.border_strong, DesignTokens::RADIUS_LG))
            .child(ChemEquationView::of_terms(
                style,
                (&view.reactants, &view.products),
                false,
                &lab.text("lab.prediction.yields"),
                style.sans(DesignTokens::TEXT_MD, 1.5),
            ))
            .child(Element::text(TextBlock::plain(
                lab.text(&format!("lab.prediction.rules.{}", view.rule_key)),
                style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary),
            )))
            .child(facts)
    }
}
