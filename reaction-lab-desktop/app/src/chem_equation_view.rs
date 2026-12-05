use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::AlignItems;
use reaction_lab_ui::{DesignTokens, Element, TextBlock, TextStyle};

use crate::chem_formula_view::ChemFormulaView;
use crate::equation_term::EquationTerm;
use crate::lab_message::LabMessage;
use crate::participant_role::ParticipantRole;
use crate::reaction_summary::ReactionSummary;
use crate::shell_style::ShellStyle;

pub(crate) struct ChemEquationView;

impl ChemEquationView {
    const ARROW_SHARE: f32 = 1.15;

    pub(crate) fn terms(reaction: &ReactionSummary, role: ParticipantRole) -> Vec<EquationTerm> {
        reaction
            .participants_in(role)
            .map(|participant| EquationTerm {
                formula: participant.formula.clone(),
                coefficient: participant.coefficient,
                state: participant.state,
            })
            .collect()
    }

    pub(crate) fn build(
        style: &ShellStyle,
        reaction: &ReactionSummary,
        reversible: bool,
        arrow_label: &str,
        text: TextStyle,
    ) -> Element<LabMessage> {
        let reactants = Self::terms(reaction, ParticipantRole::Reactant);
        let products = Self::terms(reaction, ParticipantRole::Product);

        Self::of_terms(style, (&reactants, &products), reversible, arrow_label, text)
    }

    pub(crate) fn of_terms(
        style: &ShellStyle,
        (reactants, products): (&[EquationTerm], &[EquationTerm]),
        reversible: bool,
        arrow_label: &str,
        text: TextStyle,
    ) -> Element<LabMessage> {
        let mut arrow_style = text.size(text.size * Self::ARROW_SHARE).color(style.colors.text_tertiary).weight(400);

        arrow_style.line_height = text.line_height * Self::ARROW_SHARE;

        let arrow = Element::text(
            TextBlock::plain(if reversible { "\u{21cc}" } else { "\u{2192}" }, arrow_style).single_line(),
        )
        .padding_axes(0.0, DesignTokens::SPACE_1)
        .role(Role::Image)
        .label(arrow_label);
        let mut row =
            Element::container().row().wrapping().align_items(AlignItems::BASELINE).gap(DesignTokens::SPACE_1_5);

        row = row.children(Self::side(style, reactants, text));
        row = row.child(arrow);

        row.children(Self::side(style, products, text))
    }

    pub(crate) fn side(style: &ShellStyle, terms: &[EquationTerm], text: TextStyle) -> Vec<Element<LabMessage>> {
        let operator = text.color(style.colors.text_tertiary).weight(400);
        let mut items = Vec::new();

        for (index, term) in terms.iter().enumerate() {
            if index > 0 {
                items.push(Element::text(TextBlock::plain("+", operator).single_line()));
            }

            let mut item = Element::container().row().shrink(0.0);

            if term.coefficient != 1 && term.coefficient != 0 {
                item = item.child(
                    Element::text(TextBlock::plain(term.coefficient.to_string(), text.tabular()).single_line())
                        .margin_sides(0.0, 0.18 * text.size, 0.0, 0.0),
                );
            }

            items.push(item.child(ChemFormulaView::build(style, &term.formula, 0, term.state, text)));
        }

        items
    }
}
