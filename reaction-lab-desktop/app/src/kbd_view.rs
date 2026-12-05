use reaction_lab_ui::{Border, DesignTokens, Element, IconMark, IconName, Paint, TextBlock};

use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct KbdView;

impl KbdView {
    pub(crate) fn text(style: &ShellStyle, text: &str) -> Element<LabMessage> {
        Self::frame(style)
            .child(Element::text(TextBlock::plain(text, style.mono(DesignTokens::TEXT_2XS, 1.0)).single_line()))
    }

    pub(crate) fn icon(style: &ShellStyle, icon: IconName, label: &str) -> Element<LabMessage> {
        Self::frame(style).child(Element::icon(IconMark::new(icon, 14.0))).label(label)
    }

    fn frame(style: &ShellStyle) -> Element<LabMessage> {
        Element::container()
            .row()
            .center_items()
            .centered()
            .shrink(0.0)
            .min_width(24.0)
            .min_height(22.0)
            .padding_sides(
                DesignTokens::SPACE_0_5,
                DesignTokens::SPACE_1_5,
                DesignTokens::SPACE_0_5,
                DesignTokens::SPACE_1_5,
            )
            .border_width(1.0, 1.0, 2.0, 1.0)
            .paint(
                Paint::default()
                    .background(style.colors.surface_raised)
                    .border(Border { top: 1.0, right: 1.0, bottom: 2.0, left: 1.0, color: style.colors.border_default })
                    .radius(DesignTokens::RADIUS_XS),
            )
            .color(style.colors.text_secondary)
    }
}
