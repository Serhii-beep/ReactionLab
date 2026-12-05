use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, Paint, Rgba, TextBlock};
use winit::keyboard::{Key, NamedKey};
use winit::window::CursorIcon;

use crate::control_size::ControlSize;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct SegmentedView;

impl SegmentedView {
    pub(crate) fn build(
        style: &ShellStyle,
        key: ElementKey,
        label: &str,
        options: &[(String, LabMessage)],
        checked: usize,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let last = options.len().saturating_sub(1);
        let messages: Vec<LabMessage> = options.iter().map(|(_, message)| message.clone()).collect();
        let buttons = options.iter().enumerate().map(|(index, (text, message))| {
            let selected = index == checked;
            let paint = if selected {
                Paint::default()
                    .background(colors.surface_raised)
                    .radius(DesignTokens::RADIUS_SM)
                    .border(Border::all(1.0, colors.border_default))
            } else {
                Paint::default().background(Rgba::TRANSPARENT).radius(DesignTokens::RADIUS_SM)
            };
            let messages = messages.clone();

            Element::container()
                .key(key.child("option").indexed(index))
                .row()
                .center_items()
                .height(style.control_height(ControlSize::Small))
                .padding_axes(0.0, DesignTokens::SPACE_3)
                .paint(paint)
                .focus_ring(style.focus_ring())
                .color(if selected { colors.text_primary } else { colors.text_secondary })
                .hover_color(colors.text_primary)
                .transition(style.quick())
                .on_click(message.clone())
                .on_key(move |press| {
                    let next = match &press.key {
                        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
                            if index == last {
                                0
                            } else {
                                index + 1
                            }
                        }
                        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
                            if index == 0 {
                                last
                            } else {
                                index - 1
                            }
                        }
                        Key::Named(NamedKey::Home) => 0,
                        Key::Named(NamedKey::End) => last,
                        _ => return None,
                    };

                    messages.get(next).cloned()
                })
                .focusable()
                .cursor(CursorIcon::Pointer)
                .role(Role::RadioButton)
                .toggled(selected)
                .label(text.clone())
                .child(Element::text(
                    TextBlock::plain(text.clone(), style.sans(DesignTokens::TEXT_XS, 1.25).weight(500)).single_line(),
                ))
        });

        Element::container()
            .key(key)
            .row()
            .shrink(0.0)
            .gap(DesignTokens::SPACE_0_5)
            .padding(DesignTokens::SPACE_0_5)
            .background(colors.surface_active)
            .radius(DesignTokens::RADIUS_MD)
            .role(Role::RadioGroup)
            .label(label)
            .children(buttons)
    }
}
