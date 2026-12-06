use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Element, IconMark, IconName, Paint, Rgba, TextBlock, UiRect};
use winit::window::CursorIcon;

use crate::command_bar_view::CommandBarView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::language::Language;
use crate::shell_style::ShellStyle;
use crate::theme_choice::ThemeChoice;

pub(crate) struct MenusView;

impl MenusView {
    const OFFSET: f32 = 8.0;
    const EDGE: f32 = 8.0;

    pub(crate) fn build(
        style: &ShellStyle,
        lab: &Lab,
        language_rect: Option<UiRect>,
        theme_rect: Option<UiRect>,
        window_width: f32,
    ) -> Option<Element<LabMessage>> {
        let menu = match (lab.language_menu_open, language_rect, lab.theme_menu_open, theme_rect) {
            (true, Some(trigger), _, _) => Self::languages(style, lab, trigger),
            (_, _, true, Some(trigger)) => Self::themes(style, lab, trigger, window_width),
            _ => return None,
        };

        Some(
            Element::container()
                .cover()
                .on_click(LabMessage::CloseMenus)
                .on_dismiss(LabMessage::CloseMenus)
                .child(menu),
        )
    }

    fn languages(style: &ShellStyle, lab: &Lab, trigger: UiRect) -> Element<LabMessage> {
        let colors = &style.colors;
        let options = Language::ALL.into_iter().enumerate().map(|(index, language)| {
            let chosen = language == lab.language();
            let paint = |fill: Rgba| Paint::default().background(fill).radius(DesignTokens::RADIUS_SM);

            Element::container()
                .key(CommandBarView::language_key().child("option").indexed(index))
                .row()
                .center_items()
                .gap(DesignTokens::SPACE_2)
                .fill_width()
                .min_height(DesignTokens::CONTROL_HEIGHT_SM)
                .padding_axes(DesignTokens::SPACE_1_5, DesignTokens::SPACE_2)
                .paint(paint(Rgba::TRANSPARENT))
                .hover(paint(colors.surface_active))
                .color(if chosen { colors.accent } else { colors.text_primary })
                .on_click(LabMessage::PickLanguage(language))
                .focusable()
                .autofocus()
                .cursor(CursorIcon::Pointer)
                .role(Role::ListBoxOption)
                .selected(chosen)
                .label(language.native_name())
                .child(
                    Element::text(TextBlock::plain(
                        language.native_name(),
                        style.sans(DesignTokens::TEXT_SM, 1.25).weight(if chosen { 500 } else { 400 }),
                    ))
                    .grow(1.0),
                )
                .maybe(chosen.then(|| Element::icon(IconMark::new(IconName::Check, 14.0))))
        });

        Element::container()
            .absolute()
            .inset(Some(trigger.bottom() + Self::OFFSET), None, None, Some(trigger.left))
            .min_width(trigger.width)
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
            .role(Role::ListBox)
            .label(lab.text("app.language.label"))
            .children(options)
    }

    fn themes(style: &ShellStyle, lab: &Lab, trigger: UiRect, window_width: f32) -> Element<LabMessage> {
        let colors = &style.colors;
        let width = 200.0;
        let left = (trigger.center_left() - width / 2.0).min(window_width - width - Self::EDGE).max(Self::EDGE);
        let options = ThemeChoice::ALL.into_iter().map(|choice| {
            let chosen = choice == lab.theme_choice;
            let label = lab.text(&format!("app.theme.{}", choice.key()));
            let paint = if chosen {
                Paint::default()
                    .background(colors.surface_raised)
                    .radius(DesignTokens::RADIUS_SM)
                    .border(Border::all(1.0, colors.border_default))
            } else {
                Paint::default()
                    .background(Rgba::TRANSPARENT)
                    .radius(DesignTokens::RADIUS_SM)
                    .border(Border::all(1.0, Rgba::TRANSPARENT))
            };

            Element::container()
                .key(CommandBarView::theme_key().child(choice.key()))
                .row()
                .center_items()
                .height(style.control_height(crate::control_size::ControlSize::Small))
                .padding_axes(0.0, DesignTokens::SPACE_3)
                .border_width(1.0, 1.0, 1.0, 1.0)
                .paint(paint)
                .focus_ring(style.focus_ring())
                .color(if chosen { colors.text_primary } else { colors.text_secondary })
                .hover_color(colors.text_primary)
                .transition(style.quick())
                .on_click(LabMessage::PickTheme(choice))
                .focusable()
                .autofocus()
                .cursor(CursorIcon::Pointer)
                .role(Role::RadioButton)
                .toggled(chosen)
                .label(label.clone())
                .child(Element::text(
                    TextBlock::plain(label, style.sans(DesignTokens::TEXT_XS, 1.25).weight(500)).single_line(),
                ))
        });
        let segmented = Element::container()
            .row()
            .gap(DesignTokens::SPACE_0_5)
            .padding(DesignTokens::SPACE_0_5)
            .background(colors.surface_active)
            .radius(DesignTokens::RADIUS_MD)
            .role(Role::RadioGroup)
            .label(lab.text("app.theme.label"))
            .children(options);

        Element::container()
            .absolute()
            .inset(Some(trigger.bottom() + Self::OFFSET), None, None, Some(left))
            .column()
            .min_width(192.0)
            .padding(DesignTokens::SPACE_2)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.surface_overlay)
                    .border(Border::all(1.0, colors.border_default))
                    .radius(DesignTokens::RADIUS_MD)
                    .shadows(&style.elevation(3)),
            )
            .color(colors.text_primary)
            .role(Role::Dialog)
            .label(lab.text("app.theme.label"))
            .child(segmented)
    }
}
