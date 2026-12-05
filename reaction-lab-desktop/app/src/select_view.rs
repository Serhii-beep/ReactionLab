use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, Rgba, TextBlock};
use winit::keyboard::{Key, NamedKey};
use winit::window::CursorIcon;

use crate::control_size::ControlSize;
use crate::lab_message::LabMessage;
use crate::select_action::SelectAction;
use crate::select_menu::SelectMenu;
use crate::select_popup::SelectPopup;
use crate::shell_style::ShellStyle;

pub(crate) struct SelectView;

impl SelectView {
    const OFFSET: f32 = 8.0;
    const EDGE: f32 = 8.0;
    const LIST_MAX_HEIGHT: f32 = 288.0;

    pub(crate) fn trigger(
        style: &ShellStyle,
        key: ElementKey,
        label: &str,
        shown: &str,
        menu: &SelectMenu,
        act: fn(SelectAction) -> LabMessage,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let paint = |edge: Rgba| {
            Paint::default()
                .background(colors.surface_raised)
                .border(Border::all(1.0, edge))
                .radius(DesignTokens::RADIUS_SM)
        };
        let open = menu.open;

        Element::container()
            .key(key)
            .row()
            .center_items()
            .space_between()
            .gap(DesignTokens::SPACE_2)
            .height(style.control_height(ControlSize::Medium))
            .min_width_zero()
            .padding_axes(0.0, DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(paint(colors.border_default))
            .hover(paint(colors.border_strong))
            .focus_ring(style.focus_ring().border(Border::all(1.0, colors.accent)))
            .color(colors.text_primary)
            .transition(style.quick())
            .on_click(act(SelectAction::Toggle))
            .on_key(move |press| {
                let action = match &press.key {
                    Key::Named(NamedKey::ArrowDown) => SelectAction::Step(1),
                    Key::Named(NamedKey::ArrowUp) => SelectAction::Step(-1),
                    Key::Named(NamedKey::Home) => SelectAction::First,
                    Key::Named(NamedKey::End) => SelectAction::Last,
                    Key::Named(NamedKey::Enter | NamedKey::Space) => SelectAction::Commit,
                    Key::Named(NamedKey::Escape) if open => SelectAction::Close,
                    Key::Named(NamedKey::Tab) if open => SelectAction::Close,
                    Key::Character(typed)
                        if !press.modifiers.control_key()
                            && !press.modifiers.alt_key()
                            && !press.modifiers.super_key() =>
                    {
                        let mut characters = typed.chars();

                        match (characters.next(), characters.next()) {
                            (Some(' '), None) => SelectAction::Commit,
                            (Some(character), None) => SelectAction::Type(character),
                            _ => return None,
                        }
                    }
                    _ => return None,
                };

                Some(act(action))
            })
            .focusable()
            .cursor(CursorIcon::Pointer)
            .role(Role::ComboBox)
            .label(label)
            .value(shown)
            .expanded(open)
            .controls(key.child("listbox"))
            .active_descendant(menu.active.filter(|_| open).map(|index| key.child("listbox").indexed(index)))
            .child(
                Element::text(
                    TextBlock::plain(shown, style.sans(DesignTokens::TEXT_SM, 1.5)).single_line().ellipsized(),
                )
                .min_width_zero()
                .shrink(1.0),
            )
            .child(Element::icon(IconMark::new(IconName::ChevronDown, 14.0).color(colors.text_tertiary)))
    }

    pub(crate) fn popup(
        style: &ShellStyle,
        popup: SelectPopup,
        menu: &SelectMenu,
        act: fn(SelectAction) -> LabMessage,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let SelectPopup { key, label, labels, selected, trigger, window } = popup;
        let labels = labels.as_slice();
        let options = labels.iter().enumerate().map(|(index, option)| {
            let chosen = Some(index) == selected;
            let active = Some(index) == menu.active;
            let paint = Paint::default()
                .background(if active { colors.surface_active } else { Rgba::TRANSPARENT })
                .radius(DesignTokens::RADIUS_SM);

            Element::container()
                .key(key.child("listbox").indexed(index))
                .row()
                .center_items()
                .space_between()
                .gap(DesignTokens::SPACE_2)
                .fill_width()
                .min_height(style.control_height(ControlSize::Small))
                .padding_axes(DesignTokens::SPACE_1_5, DesignTokens::SPACE_2)
                .paint(paint)
                .color(if chosen { colors.accent } else { colors.text_primary })
                .on_click(act(SelectAction::Pick(index)))
                .on_hover(move |_| act(SelectAction::Hover(index)))
                .cursor(CursorIcon::Pointer)
                .role(Role::ListBoxOption)
                .selected(chosen)
                .label(option.clone())
                .child(
                    Element::text(
                        TextBlock::plain(
                            option.clone(),
                            style.sans(DesignTokens::TEXT_SM, 1.25).weight(if chosen { 500 } else { 400 }),
                        )
                        .single_line()
                        .ellipsized(),
                    )
                    .min_width_zero()
                    .shrink(1.0),
                )
                .maybe(chosen.then(|| Element::icon(IconMark::new(IconName::Check, 14.0))))
        });
        let rows = labels.len() as f32;
        let estimated_height = (rows * style.control_height(ControlSize::Small) + 2.0 * DesignTokens::SPACE_1 + 2.0)
            .min(Self::LIST_MAX_HEIGHT);
        let below = trigger.bottom() + Self::OFFSET;
        let top = if below + estimated_height <= window.1 - Self::EDGE || trigger.top - Self::OFFSET < estimated_height
        {
            below
        } else {
            trigger.top - Self::OFFSET - estimated_height
        };
        let left = trigger.left.min(window.0 - trigger.width.max(1.0) - Self::EDGE).max(Self::EDGE);
        let list = Element::container()
            .key(key.child("listbox"))
            .absolute()
            .inset(Some(top), None, None, Some(left))
            .min_width(trigger.width)
            .max_width(window.0 - 2.0 * Self::EDGE)
            .max_height(Self::LIST_MAX_HEIGHT)
            .column()
            .padding(DesignTokens::SPACE_1)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.surface_overlay)
                    .border(Border::all(1.0, colors.border_default))
                    .radius(DesignTokens::RADIUS_MD)
                    .shadows(&style.elevation(3)),
            )
            .scroll_vertically()
            .role(Role::ListBox)
            .label(label)
            .children(options);

        Element::container().cover().on_click(act(SelectAction::Close)).on_dismiss(act(SelectAction::Close)).child(list)
    }
}
