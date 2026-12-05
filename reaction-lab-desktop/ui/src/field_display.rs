use crate::field_state::FieldState;
use crate::text_block::TextBlock;
use crate::text_field::TextField;

pub(crate) struct FieldDisplay;

impl FieldDisplay {
    pub(crate) fn block_of<Message>(field: &TextField<Message>, state: Option<&FieldState>) -> (TextBlock, bool) {
        let preedit = state.and_then(|state| state.preedit.as_deref()).filter(|text| !text.is_empty());

        if field.value.is_empty() && preedit.is_none() {
            let style = field.style.color(field.placeholder_color);

            return (TextBlock::plain(field.placeholder.clone(), style).single_line(), true);
        }

        let mut shown = field.value.clone();

        if let (Some(preedit), Some(state)) = (preedit, state) {
            shown.insert_str(state.caret.min(shown.len()), preedit);
        }

        (TextBlock::plain(shown, field.style).single_line(), false)
    }

    pub(crate) fn caret_left(buffer: &cosmic_text::Buffer, index: usize) -> f32 {
        let mut left = 0.0;

        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                if index <= glyph.start {
                    return glyph.x;
                }

                left = glyph.x + glyph.w;
            }
        }

        left
    }
}
