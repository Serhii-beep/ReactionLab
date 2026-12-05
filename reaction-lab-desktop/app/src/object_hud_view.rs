use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, IconName, Paint, TextBlock};

use crate::buttons::Buttons;
use crate::chem_formula_view::ChemFormulaView;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::hud_placement::HudPlacement;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct ObjectHudView;

impl ObjectHudView {
    pub(crate) const TOOLBAR_WIDTH: f32 = 166.0;
    pub(crate) const TOOLBAR_HEIGHT: f32 = 38.0;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("object-hud")
    }

    pub(crate) fn caption_key() -> ElementKey {
        Self::key().child("caption")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, placement: HudPlacement) -> Option<Element<LabMessage>> {
        let substance = lab.hud_substance().filter(|_| placement.visible)?;
        let colors = &style.colors;
        let selected = lab.selected_id().is_some();
        let key = Self::key();
        let glass = |radius: f32| {
            Paint::default()
                .background(colors.glass_bg)
                .border(Border::all(1.0, colors.glass_border))
                .radius(radius)
                .shadows(&style.elevation(4))
                .glass()
        };
        let toolbar = placement.toolbar.filter(|_| selected).map(|(left, top)| {
            Element::container()
                .key(key.child("toolbar"))
                .absolute()
                .inset(Some(top), None, None, Some(left))
                .row()
                .gap(DesignTokens::SPACE_1)
                .padding(DesignTokens::SPACE_1)
                .border_width(1.0, 1.0, 1.0, 1.0)
                .paint(glass(DesignTokens::RADIUS_LG))
                .role(Role::Toolbar)
                .label(lab.text("lab.object.label"))
                .child(Buttons::icon(
                    style,
                    key.child("focus"),
                    ControlSize::Small,
                    IconName::Crosshair,
                    &lab.text("lab.object.focus"),
                    LabMessage::FocusAnchored,
                ))
                .child(Buttons::icon(
                    style,
                    key.child("about"),
                    ControlSize::Small,
                    IconName::Info,
                    &lab.text("lab.object.about"),
                    LabMessage::AboutAnchored,
                ))
                .child(Buttons::icon(
                    style,
                    key.child("add"),
                    ControlSize::Small,
                    IconName::Plus,
                    &lab.text("lab.object.addOne"),
                    LabMessage::AddAnchored,
                ))
                .child(Buttons::icon(
                    style,
                    key.child("remove"),
                    ControlSize::Small,
                    IconName::Minus,
                    &lab.text("lab.object.removeOne"),
                    LabMessage::RemoveAnchored,
                ))
                .child(Buttons::icon(
                    style,
                    key.child("deselect"),
                    ControlSize::Small,
                    IconName::X,
                    &lab.text("lab.object.deselect"),
                    LabMessage::Deselect,
                ))
                .on_key(|press| press.is_named(winit::keyboard::NamedKey::Escape).then_some(LabMessage::Deselect))
        });
        let font_size = if selected { DesignTokens::TEXT_SM } else { DesignTokens::TEXT_XS };
        let count = lab.workspace.count_of(&substance.id);
        let dot = |text: String, mono: bool| {
            let separator = Element::text(
                TextBlock::plain("\u{b7}", style.sans(font_size, 1.5).color(colors.text_tertiary)).single_line(),
            );
            let text_style = if mono {
                style.mono(DesignTokens::TEXT_XS, 1.5).color(colors.text_tertiary)
            } else {
                style.sans(font_size, 1.5).color(colors.text_secondary)
            };

            Element::container()
                .row()
                .center_items()
                .gap(DesignTokens::SPACE_2)
                .child(separator)
                .child(Element::text(TextBlock::plain(text, text_style).single_line()))
        };
        let mass = substance.weight_grams_per_mole.filter(|_| selected).map(|mass| {
            lab.format("lab.object.mass", &[("mass", DecimalFormat::format(mass, 0, 3, lab.language()).into())])
        });
        let caption = Element::container()
            .key(Self::caption_key())
            .absolute()
            .inset(Some(placement.caption.1), None, None, Some(placement.caption.0))
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .padding_axes(DesignTokens::SPACE_1, DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(glass(DesignTokens::RADIUS_MD))
            .color(colors.text_primary)
            .pointer_through()
            .child(ChemFormulaView::build(
                style,
                &substance.formula,
                0,
                substance.state_at_room_temperature,
                style.sans(font_size, 1.5).weight(600),
            ))
            .child(dot(substance.name.clone(), false))
            .maybe((count > 1).then(|| dot(lab.format("lab.object.copies", &[("count", count.into())]), true)))
            .maybe(mass.map(|mass| dot(mass, true)));

        Some(
            Element::container()
                .key(key)
                .cover()
                .pointer_through()
                .enter_from(Paint::default().opacity(0.0), style.quick())
                .maybe(toolbar)
                .child(caption),
        )
    }
}
