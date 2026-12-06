use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::style_helpers::{auto, fr, length, minmax};
use reaction_lab_ui::taffy::{AlignItems, JustifyContent, TrackSizingFunction};
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, Rgba, TextBlock};
use winit::window::CursorIcon;

use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::control_size::ControlSize;
use crate::kbd_view::KbdView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct CommandBarView;

impl CommandBarView {
    pub(crate) fn key() -> ElementKey {
        ElementKey::named("command-bar")
    }

    pub(crate) fn language_key() -> ElementKey {
        Self::key().child("language")
    }

    pub(crate) fn theme_key() -> ElementKey {
        Self::key().child("theme")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let key = Self::key();
        let columns: Vec<TrackSizingFunction> =
            vec![minmax(length(0.0), fr(1.0)), auto(), minmax(length(0.0), fr(1.0))];
        let titles = Element::container()
            .row()
            .align_items(AlignItems::CENTER)
            .gap(DesignTokens::SPACE_2)
            .min_width_zero()
            .child(Element::text(
                TextBlock::plain(lab.text("app.title"), style.sans(DesignTokens::TEXT_MD, 1.5).weight(500))
                    .single_line(),
            ))
            .child(
                Element::text(
                    TextBlock::plain(
                        lab.text("app.experiment.untitled"),
                        style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary),
                    )
                    .ellipsized(),
                )
                .min_width_zero()
                .shrink(1.0),
            );
        let actions = Element::container()
            .row()
            .center_items()
            .justify(JustifyContent::FLEX_END)
            .gap(DesignTokens::SPACE_1)
            .child(Self::action(
                style,
                key.child("table"),
                &lab.text("app.periodicTable"),
                IconName::Atom,
                LabMessage::ToggleTable,
            ))
            .child(
                Self::action(
                    style,
                    key.child("build"),
                    &lab.text("app.build"),
                    IconName::Hexagon,
                    LabMessage::ToggleBuilder,
                )
                .toggled(lab.builder_active()),
            )
            .child(
                Self::action(
                    style,
                    key.child("conditions"),
                    &lab.conditions_label(),
                    IconName::Thermometer,
                    LabMessage::ToggleConditions,
                )
                .toggled(lab.conditions_open),
            )
            .child(Self::language(style, lab))
            .child(
                Buttons::icon(
                    style,
                    Self::theme_key(),
                    ControlSize::Small,
                    IconName::SunMoon,
                    &lab.text("app.theme.label"),
                    LabMessage::ToggleThemeMenu,
                )
                .expanded(lab.theme_menu_open),
            );

        Element::container()
            .key(key)
            .grid(columns, Vec::new())
            .align_items(AlignItems::CENTER)
            .gap(DesignTokens::SPACE_4)
            .fill_width()
            .height(style.bar_height())
            .shrink(0.0)
            .padding_axes(0.0, DesignTokens::SPACE_4)
            .border_width(0.0, 0.0, 1.0, 0.0)
            .paint(
                Paint::default().background(colors.glass_bg).border(Border::bottom(1.0, colors.glass_border)).glass(),
            )
            .color(colors.text_primary)
            .role(Role::Banner)
            .child(titles)
            .child(Element::container().row().centered().min_width_zero().child(Self::search_cue(style, lab)))
            .child(actions)
    }

    fn action(
        style: &ShellStyle,
        key: ElementKey,
        label: &str,
        icon: IconName,
        message: LabMessage,
    ) -> Element<LabMessage> {
        if style.until_wide {
            Buttons::icon(style, key, ControlSize::Small, icon, label, message)
        } else {
            Buttons::text(style, key, ButtonVariant::Ghost, ControlSize::Small, label, Some(icon), message)
        }
    }

    fn search_cue(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let paint = |edge: Rgba| {
            Paint::default()
                .background(colors.surface_raised)
                .border(Border::all(1.0, edge))
                .radius(DesignTokens::RADIUS_SM)
        };
        let keys = Element::container()
            .row()
            .gap(DesignTokens::SPACE_1)
            .child(KbdView::text(style, "Ctrl"))
            .child(KbdView::text(style, "K"));
        let label = lab.text("app.search");

        Element::container()
            .key(Self::key().child("search"))
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .width(if style.until_desktop { 320.0 } else { 448.0 })
            .min_width_zero()
            .shrink(1.0)
            .height(style.control_height(ControlSize::Small))
            .padding_sides(0.0, DesignTokens::SPACE_1, 0.0, DesignTokens::SPACE_2)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(paint(colors.border_default))
            .hover(paint(colors.border_strong))
            .focus_ring(style.focus_ring())
            .transition(style.quick())
            .color(colors.text_tertiary)
            .on_click(LabMessage::OpenPalette)
            .focusable()
            .cursor(CursorIcon::Pointer)
            .role(reaction_lab_ui::accesskit::Role::Button)
            .label(label.clone())
            .shortcut("Ctrl+K")
            .child(Element::icon(IconMark::new(IconName::Search, 14.0)))
            .child(
                Element::text(TextBlock::plain(label, style.sans(DesignTokens::TEXT_XS, 1.5)).ellipsized())
                    .grow(1.0)
                    .min_width_zero(),
            )
            .maybe((!style.until_desktop).then_some(keys))
    }

    fn language(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let paint = |edge: Rgba| {
            Paint::default()
                .background(colors.surface_raised)
                .border(Border::all(1.0, edge))
                .radius(DesignTokens::RADIUS_SM)
        };

        Element::container()
            .key(Self::language_key())
            .row()
            .center_items()
            .justify(JustifyContent::SPACE_BETWEEN)
            .gap(DesignTokens::SPACE_2)
            .width(144.0)
            .height(style.control_height(ControlSize::Small))
            .padding_axes(0.0, DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(paint(colors.border_default))
            .hover(paint(colors.border_strong))
            .focus_ring(style.focus_ring())
            .transition(style.quick())
            .color(colors.text_primary)
            .on_click(LabMessage::ToggleLanguageMenu)
            .focusable()
            .cursor(CursorIcon::Pointer)
            .role(Role::ComboBox)
            .label(lab.text("app.language.label"))
            .value(lab.language().native_name())
            .expanded(lab.language_menu_open)
            .child(Element::text(
                TextBlock::plain(lab.language().native_name(), style.sans(DesignTokens::TEXT_SM, 1.5)).single_line(),
            ))
            .child(Element::icon(IconMark::new(IconName::ChevronDown, 14.0).color(colors.text_tertiary)))
    }
}
