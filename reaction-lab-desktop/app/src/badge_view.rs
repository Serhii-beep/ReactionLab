use reaction_lab_ui::{DesignTokens, Element, TextBlock};

use crate::badge_tone::BadgeTone;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct BadgeView;

impl BadgeView {
    pub(crate) fn text(style: &ShellStyle, tone: BadgeTone, text: &str) -> Element<LabMessage> {
        Self::frame(style, tone).child(Element::text(TextBlock::plain(text, Self::text_style(style)).single_line()))
    }

    pub(crate) fn frame(style: &ShellStyle, tone: BadgeTone) -> Element<LabMessage> {
        let colors = &style.colors;
        let (surface, text) = match tone {
            BadgeTone::Neutral => (colors.surface_active, colors.text_secondary),
            BadgeTone::Info => (colors.info, colors.accent_contrast),
            BadgeTone::Success => (colors.success, colors.accent_contrast),
            BadgeTone::Warning => (colors.warning, colors.accent_contrast),
        };

        Element::container()
            .row()
            .center_items()
            .shrink(0.0)
            .gap(DesignTokens::SPACE_1)
            .padding_axes(DesignTokens::SPACE_0_5, DesignTokens::SPACE_2)
            .background(surface)
            .radius(DesignTokens::RADIUS_FULL)
            .color(text)
    }

    pub(crate) fn text_style(style: &ShellStyle) -> reaction_lab_ui::TextStyle {
        style.sans(DesignTokens::TEXT_2XS, 1.25).weight(500)
    }
}
