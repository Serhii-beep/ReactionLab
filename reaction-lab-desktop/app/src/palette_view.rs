use std::rc::Rc;

use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::{AlignItems, JustifyContent};
use reaction_lab_ui::{
    Border, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, Rgba, TextBlock, TextField,
};
use winit::keyboard::NamedKey;
use winit::window::CursorIcon;

use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::chem_equation_view::ChemEquationView;
use crate::chem_formula_view::ChemFormulaView;
use crate::control_size::ControlSize;
use crate::kbd_view::KbdView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::palette_choice::PaletteChoice;
use crate::palette_option::PaletteOption;
use crate::shell_style::ShellStyle;

pub(crate) struct PaletteView;

impl PaletteView {
    pub(crate) fn key() -> ElementKey {
        ElementKey::named("palette")
    }

    pub(crate) fn option_key(index: usize) -> ElementKey {
        Self::key().child("option").indexed(index)
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, height: f32) -> Element<LabMessage> {
        let colors = &style.colors;
        let key = Self::key();
        let label = lab.text("lab.palette.label");
        let options = lab.palette_options();
        let field = TextField {
            value: lab.palette_query.clone(),
            placeholder: lab.text("lab.palette.placeholder"),
            style: style.sans(DesignTokens::TEXT_LG, 1.25),
            placeholder_color: colors.text_tertiary,
            caret_color: colors.text_primary,
            selection_color: colors.accent_subtle,
            on_input: Rc::new(LabMessage::PaletteQueryChanged),
        };
        let field_row = Element::container()
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .padding_sides(0.0, 0.0, 0.0, DesignTokens::SPACE_4)
            .border_width(0.0, 0.0, 1.0, 0.0)
            .paint(Paint::default().border(Border::bottom(1.0, colors.border_subtle)))
            .color(colors.text_tertiary)
            .child(Element::icon(IconMark::new(IconName::Search, 14.0)))
            .child(
                Element::field(field)
                    .key(key.child("field"))
                    .grow(1.0)
                    .height(style.control_height(ControlSize::Large))
                    .padding_axes(0.0, DesignTokens::SPACE_3)
                    .color(colors.text_primary)
                    .autofocus()
                    .focusable()
                    .cursor(CursorIcon::Text)
                    .role(Role::ComboBox)
                    .label(label.clone())
                    .expanded(true)
                    .controls(key.child("listbox"))
                    .active_descendant(lab.palette_active.map(Self::option_key))
                    .on_key(|press| {
                        if press.is_named(NamedKey::ArrowDown) {
                            Some(LabMessage::PaletteStep(1))
                        } else if press.is_named(NamedKey::ArrowUp) {
                            Some(LabMessage::PaletteStep(-1))
                        } else if press.is_named(NamedKey::Home) {
                            Some(LabMessage::PaletteFirst)
                        } else if press.is_named(NamedKey::End) {
                            Some(LabMessage::PaletteLast)
                        } else if press.is_named(NamedKey::Enter) {
                            Some(LabMessage::PalettePickActive)
                        } else {
                            None
                        }
                    }),
            )
            .maybe(style.until_desktop.then(|| {
                Buttons::text(
                    style,
                    key.child("cancel"),
                    ButtonVariant::Ghost,
                    ControlSize::Small,
                    &lab.text("lab.palette.cancel"),
                    None,
                    LabMessage::ClosePalette,
                )
                .margin_sides(0.0, DesignTokens::SPACE_2, 0.0, 0.0)
            }));
        let mut listbox = Element::container()
            .key(key.child("listbox"))
            .column()
            .max_height(288.0)
            .min_height_zero()
            .shrink(1.0)
            .padding(DesignTokens::SPACE_1)
            .scroll_vertically()
            .role(Role::ListBox)
            .label(label.clone());
        let mut previous_group: Option<&str> = None;

        for (index, option) in options.iter().enumerate() {
            if previous_group != Some(option.group.as_str()) {
                listbox = listbox.child(Self::group_header(style, &option.group));
                previous_group = Some(option.group.as_str());
            }

            listbox = listbox.child(Self::option(style, lab, index, option));
        }

        if options.is_empty() && !lab.palette_busy() {
            listbox = listbox.child(
                Element::text(TextBlock::plain(
                    lab.palette_empty_text(),
                    style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_tertiary),
                ))
                .padding(DesignTokens::SPACE_2)
                .role(Role::Status),
            );
        }

        let hints = (!style.until_desktop).then(|| Self::hints(style, lab));
        let panel = Element::container()
            .key(key.child("panel"))
            .column()
            .width(512.0)
            .max_width_percent(1.0)
            .max_height(height - 2.0 * DesignTokens::SPACE_4)
            .margin_sides((height * 0.12).round(), 0.0, 0.0, 0.0)
            .paint(
                Paint::default()
                    .background(colors.surface_panel)
                    .radius(DesignTokens::RADIUS_PANEL)
                    .shadows(&style.elevation(4)),
            )
            .clip()
            .color(colors.text_primary)
            .modal()
            .on_dismiss(LabMessage::ClosePalette)
            .role(Role::Dialog)
            .label(label)
            .child(field_row)
            .child(listbox)
            .maybe(hints);

        Element::container()
            .cover()
            .column()
            .align_items(AlignItems::CENTER)
            .justify(JustifyContent::FLEX_START)
            .padding_axes(0.0, DesignTokens::SPACE_4)
            .child(
                Element::container()
                    .key(key.child("scrim"))
                    .absolute()
                    .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .background(colors.scrim)
                    .on_click(LabMessage::ClosePalette)
                    .access_hidden(),
            )
            .child(panel)
    }

    fn group_header(style: &ShellStyle, group: &str) -> Element<LabMessage> {
        Element::text(TextBlock::plain(
            group.to_uppercase(),
            style
                .mono(DesignTokens::TEXT_2XS, 1.5)
                .letter_spacing(DesignTokens::TRACKING_WIDE)
                .color(style.colors.text_tertiary),
        ))
        .padding_sides(DesignTokens::SPACE_2, DesignTokens::SPACE_2, DesignTokens::SPACE_1, DesignTokens::SPACE_2)
        .access_hidden()
    }

    fn option(style: &ShellStyle, lab: &Lab, index: usize, option: &PaletteOption) -> Element<LabMessage> {
        let colors = &style.colors;
        let active = lab.palette_active == Some(index);
        let text = style.sans(DesignTokens::TEXT_SM, 1.25);
        let name = |name: &str| {
            Element::text(TextBlock::plain(name, text.color(colors.text_secondary)).ellipsized())
                .min_width_zero()
                .shrink(1.0)
        };
        let content = match &option.choice {
            PaletteChoice::Substance(substance) => Element::container()
                .row()
                .gap(DesignTokens::SPACE_2)
                .min_width_zero()
                .child(ChemFormulaView::build(style, &substance.formula, 0, substance.state_at_room_temperature, text))
                .child(name(&substance.name)),
            PaletteChoice::Molecule(molecule) => Element::container()
                .row()
                .gap(DesignTokens::SPACE_2)
                .min_width_zero()
                .child(ChemFormulaView::build(style, &molecule.hill_formula, 0, None, text))
                .child(name(&molecule.name)),
            PaletteChoice::Element(element) => Element::container()
                .row()
                .center_items()
                .gap(DesignTokens::SPACE_2)
                .min_width_zero()
                .child(
                    Element::container()
                        .row()
                        .centered()
                        .center_items()
                        .min_width(32.0)
                        .padding_axes(0.0, DesignTokens::SPACE_1)
                        .background(colors.surface_active)
                        .radius(DesignTokens::RADIUS_XS)
                        .child(Element::text(
                            TextBlock::plain(
                                element.symbol.clone(),
                                style.mono(DesignTokens::TEXT_XS, 1.25).weight(500),
                            )
                            .single_line(),
                        )),
                )
                .child(name(&element.name)),
            PaletteChoice::Build
            | PaletteChoice::Conditions
            | PaletteChoice::AppAbout
            | PaletteChoice::CheckForUpdates => {
                let icon = match option.choice {
                    PaletteChoice::Build => IconName::Hexagon,
                    PaletteChoice::Conditions => IconName::Thermometer,
                    PaletteChoice::AppAbout => IconName::Info,
                    _ => IconName::RefreshCw,
                };

                Element::container()
                    .row()
                    .gap(DesignTokens::SPACE_2)
                    .min_width_zero()
                    .child(Element::icon(IconMark::new(icon, 14.0)))
                    .child(name(&option.label))
            }
            PaletteChoice::Reaction(reaction) => ChemEquationView::build(
                style,
                reaction,
                reaction.is_reversible,
                &lab.text("lab.reactions.yields"),
                text,
            ),
        };

        Element::container()
            .key(Self::option_key(index))
            .row()
            .center_items()
            .justify(JustifyContent::SPACE_BETWEEN)
            .gap(DesignTokens::SPACE_2)
            .fill_width()
            .min_height(DesignTokens::CONTROL_HEIGHT_SM)
            .padding_axes(DesignTokens::SPACE_1_5, DesignTokens::SPACE_2)
            .paint(
                Paint::default()
                    .background(if active { colors.surface_active } else { Rgba::TRANSPARENT })
                    .radius(DesignTokens::RADIUS_SM),
            )
            .color(colors.text_primary)
            .on_click(LabMessage::PalettePick(index))
            .on_hover(move |_| LabMessage::PaletteHover(index))
            .cursor(CursorIcon::Pointer)
            .role(Role::ListBoxOption)
            .label(option.label.clone())
            .child(content)
    }

    fn hints(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let hint = |keys: Vec<Element<LabMessage>>, text: String| {
            Element::container()
                .row()
                .center_items()
                .gap(DesignTokens::SPACE_1)
                .children(keys)
                .child(Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_2XS, 1.5)).single_line()))
        };

        Element::container()
            .row()
            .gap(DesignTokens::SPACE_4)
            .padding_axes(DesignTokens::SPACE_2, DesignTokens::SPACE_3)
            .border_width(1.0, 0.0, 0.0, 0.0)
            .paint(Paint::default().background(colors.surface_base).border(Border::top(1.0, colors.border_subtle)))
            .color(colors.text_tertiary)
            .child(hint(
                vec![
                    KbdView::icon(style, IconName::ArrowUp, &lab.text("lab.palette.up")),
                    KbdView::icon(style, IconName::ArrowDown, &lab.text("lab.palette.down")),
                ],
                lab.text("lab.palette.navigate"),
            ))
            .child(hint(
                vec![KbdView::icon(style, IconName::CornerDownLeft, &lab.text("lab.palette.enter"))],
                lab.text("lab.palette.add"),
            ))
            .child(hint(vec![KbdView::text(style, "Esc")], lab.text("lab.palette.close")))
    }
}
