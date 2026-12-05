use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, Rgba, TextBlock};
use winit::window::CursorIcon;

use crate::button_variant::ButtonVariant;
use crate::control_size::ControlSize;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct Buttons;

impl Buttons {
    pub(crate) fn text(
        style: &ShellStyle,
        key: ElementKey,
        variant: ButtonVariant,
        size: ControlSize,
        label: &str,
        icon: Option<IconName>,
        message: LabMessage,
    ) -> Element<LabMessage> {
        let font_size = match size {
            ControlSize::Small => DesignTokens::TEXT_XS,
            ControlSize::Medium => DesignTokens::TEXT_SM,
            ControlSize::Large => DesignTokens::TEXT_MD,
        };
        let padding = match size {
            ControlSize::Small => DesignTokens::SPACE_2,
            ControlSize::Medium => DesignTokens::SPACE_3,
            ControlSize::Large => DesignTokens::SPACE_4,
        };

        Self::frame(style, key, variant, message)
            .height(style.control_height(size))
            .padding_axes(0.0, padding)
            .gap(DesignTokens::SPACE_2)
            .maybe(icon.map(|icon| Element::icon(IconMark::new(icon, 14.0))))
            .child(Element::text(TextBlock::plain(label, style.sans(font_size, 1.25).weight(500)).single_line()))
            .label(label)
    }

    pub(crate) fn icon(
        style: &ShellStyle,
        key: ElementKey,
        size: ControlSize,
        icon: IconName,
        label: &str,
        message: LabMessage,
    ) -> Element<LabMessage> {
        let side = style.control_height(size);

        Self::frame(style, key, ButtonVariant::Ghost, message)
            .size(side, side)
            .child(Element::icon(IconMark::new(icon, 14.0)))
            .label(label)
    }

    pub(crate) fn toggle_icon(
        style: &ShellStyle,
        key: ElementKey,
        icon: IconName,
        label: &str,
        pressed: bool,
        message: LabMessage,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let button = Self::icon(style, key, ControlSize::Small, icon, label, message).toggled(pressed);

        if !pressed {
            return button;
        }

        let paint = |fill: Rgba| {
            Paint::default().background(fill).border(Border::all(1.0, colors.accent)).radius(DesignTokens::RADIUS_SM)
        };

        button
            .paint(paint(colors.accent_subtle))
            .hover(paint(colors.surface_hover))
            .pressed(paint(colors.surface_active))
            .color(colors.accent)
            .hover_color(colors.text_primary)
    }

    pub(crate) fn frame(
        style: &ShellStyle,
        key: ElementKey,
        variant: ButtonVariant,
        message: LabMessage,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let (background, hover, pressed, border, hover_border, color, hover_color) = match variant {
            ButtonVariant::Primary => (
                colors.accent,
                colors.accent_hover,
                colors.accent_pressed,
                Rgba::TRANSPARENT,
                Rgba::TRANSPARENT,
                colors.accent_contrast,
                colors.accent_contrast,
            ),
            ButtonVariant::Secondary => (
                colors.surface_raised,
                colors.surface_hover,
                colors.surface_active,
                colors.border_default,
                colors.border_strong,
                colors.text_primary,
                colors.text_primary,
            ),
            ButtonVariant::Ghost => (
                Rgba::TRANSPARENT,
                colors.surface_hover,
                colors.surface_active,
                Rgba::TRANSPARENT,
                Rgba::TRANSPARENT,
                colors.text_secondary,
                colors.text_primary,
            ),
        };
        let paint = |fill: Rgba, edge: Rgba| {
            Paint::default().background(fill).border(Border::all(1.0, edge)).radius(DesignTokens::RADIUS_SM)
        };

        Element::container()
            .key(key)
            .row()
            .center_items()
            .centered()
            .shrink(0.0)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(paint(background, border))
            .hover(paint(hover, hover_border))
            .pressed(paint(pressed, hover_border))
            .focus_ring(style.focus_ring())
            .color(color)
            .hover_color(hover_color)
            .transition(style.quick())
            .on_click(message)
            .focusable()
            .cursor(CursorIcon::Pointer)
            .role(Role::Button)
    }

    pub(crate) fn disabled_when(element: Element<LabMessage>, disabled: bool) -> Element<LabMessage> {
        if disabled { element.disabled(true).opacity(0.5).cursor(CursorIcon::NotAllowed) } else { element }
    }
}
