use reaction_lab_ui::{Element, Paint, TextBlock, TextStyle};

use crate::lab_message::LabMessage;
use crate::matter_state::MatterState;
use crate::shell_style::ShellStyle;

pub(crate) struct ChemFormulaView;

impl ChemFormulaView {
    const INTER_ASCENT: f32 = 0.96875;
    const INTER_DESCENT: f32 = 0.241211;
    const SCRIPT_SHARE: f32 = 0.75;
    const STATE_SHARE: f32 = 0.85;

    pub(crate) fn build(
        style: &ShellStyle,
        formula: &str,
        charge: i32,
        state: Option<MatterState>,
        text: TextStyle,
    ) -> Element<LabMessage> {
        let text = text.tabular();
        let script = text.size(text.size * Self::SCRIPT_SHARE);
        let mut row = Element::container().row().shrink(0.0);

        for (part, subscript) in Self::parts(formula) {
            row = row.child(if subscript {
                Self::shifted(&part, script, Self::baseline_drop(text.size, script.size) + 0.25 * script.size)
            } else {
                Element::text(TextBlock::plain(part, text).single_line())
            });
        }

        if let Some(charge) = Self::charge_text(charge) {
            row = row.child(Self::shifted(
                &charge,
                script,
                Self::baseline_drop(text.size, script.size) - 0.5 * script.size,
            ));
        }

        if let Some((state, symbol)) = state.and_then(|state| state.symbol().map(|symbol| (state, symbol))) {
            let small = text.size(text.size * Self::STATE_SHARE).weight(400).color(style.colors.state(state));

            row =
                row.child(
                    Self::shifted(&format!("({symbol})"), small, Self::baseline_drop(text.size, small.size))
                        .margin_sides(0.0, 0.0, 0.0, 0.125 * text.size),
                );
        }

        row
    }

    pub(crate) fn shifted(text: &str, style: TextStyle, drop: f32) -> Element<LabMessage> {
        Element::text(TextBlock::plain(text, style).single_line()).paint(Paint::default().offset(0.0, drop))
    }

    pub(crate) fn baseline_drop(main_size: f32, size: f32) -> f32 {
        (Self::INTER_ASCENT - Self::INTER_DESCENT) * (main_size - size) / 2.0
    }

    fn parts(formula: &str) -> Vec<(String, bool)> {
        let mut parts: Vec<(String, bool)> = Vec::new();
        let mut run = String::new();
        let mut run_digits = false;

        for character in formula.chars() {
            let digit = character.is_ascii_digit();

            if !run.is_empty() && digit != run_digits {
                parts.push(Self::finished(std::mem::take(&mut run), run_digits, &parts));
            }

            run.push(character);
            run_digits = digit;
        }

        if !run.is_empty() {
            parts.push(Self::finished(run, run_digits, &parts));
        }

        parts
    }

    fn finished(run: String, digits: bool, parts: &[(String, bool)]) -> (String, bool) {
        let subscript = digits
            && parts
                .last()
                .and_then(|(previous, _)| previous.chars().last())
                .is_some_and(|last| last.is_ascii_alphabetic() || last == ')' || last == ']');

        (run, subscript)
    }

    pub(crate) fn charge_text(charge: i32) -> Option<String> {
        if charge == 0 {
            return None;
        }

        let sign = if charge < 0 { '\u{2212}' } else { '+' };
        let magnitude = charge.unsigned_abs();

        Some(if magnitude == 1 { sign.to_string() } else { format!("{magnitude}{sign}") })
    }
}
