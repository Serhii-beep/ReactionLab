use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::{AlignItems, JustifyContent};
use reaction_lab_ui::{CornerRadii, DesignTokens, Element, ElementKey, IconName, Paint, TextBlock};

use crate::buttons::Buttons;
use crate::control_size::ControlSize;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct SheetView;

impl SheetView {
    pub(crate) fn bottom(
        style: &ShellStyle,
        key: ElementKey,
        title: &str,
        close_label: &str,
        close: LabMessage,
        body: Element<LabMessage>,
    ) -> Element<LabMessage> {
        let header = Element::container()
            .row()
            .align_items(AlignItems::FLEX_START)
            .justify(JustifyContent::SPACE_BETWEEN)
            .gap(DesignTokens::SPACE_3)
            .child(Element::text(
                TextBlock::plain(
                    title,
                    style.sans(DesignTokens::TEXT_XL, 1.25).weight(500).color(style.colors.text_primary),
                )
                .single_line(),
            ))
            .child(Buttons::icon(
                style,
                key.child("close"),
                ControlSize::Small,
                IconName::X,
                close_label,
                close.clone(),
            ));
        let panel = Element::container()
            .key(key)
            .column()
            .fill_width()
            .max_height_percent(0.9)
            .gap(DesignTokens::SPACE_4)
            .padding(DesignTokens::SPACE_5)
            .paint(
                Paint::default()
                    .background(style.colors.surface_panel)
                    .radii(CornerRadii::top(DesignTokens::RADIUS_PANEL))
                    .shadows(&style.elevation(4)),
            )
            .color(style.colors.text_primary)
            .role(Role::Dialog)
            .label(title)
            .on_dismiss(close)
            .child(header)
            .child(body.min_height_zero().shrink(1.0));

        Element::container().cover().column().justify(JustifyContent::FLEX_END).child(panel)
    }
}
