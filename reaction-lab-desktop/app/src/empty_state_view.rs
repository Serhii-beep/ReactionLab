use reaction_lab_ui::{DesignTokens, Element, IconMark, IconName, TextAlignment, TextBlock};

use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct EmptyStateView;

impl EmptyStateView {
    pub(crate) fn build(
        style: &ShellStyle,
        icon: IconName,
        danger: bool,
        heading: &str,
        description: Option<&str>,
        actions: Vec<Element<LabMessage>>,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let icon_color = if danger { colors.danger } else { colors.text_tertiary };

        Element::container()
            .column()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .padding_axes(DesignTokens::SPACE_8, DesignTokens::SPACE_4)
            .child(Element::icon(IconMark::new(icon, 20.0).color(icon_color)))
            .child(Element::text(
                TextBlock::plain(
                    heading,
                    style.sans(DesignTokens::TEXT_LG, 1.25).weight(500).color(colors.text_primary),
                )
                .aligned(TextAlignment::Center),
            ))
            .maybe(description.map(|description| {
                Element::text(
                    TextBlock::plain(description, style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary))
                        .aligned(TextAlignment::Center),
                )
                .max_width(512.0)
            }))
            .maybe((!actions.is_empty()).then(|| {
                Element::container()
                    .row()
                    .gap(DesignTokens::SPACE_2)
                    .margin_sides(DesignTokens::SPACE_2, 0.0, 0.0, 0.0)
                    .children(actions)
            }))
    }
}
