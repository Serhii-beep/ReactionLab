use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::{AlignSelf, JustifyContent};
use reaction_lab_ui::{
    Border, BoxShadow, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, Rgba, TextBlock, UiRect,
};
use winit::window::CursorIcon;

use crate::buttons::Buttons;
use crate::chem_formula_view::ChemFormulaView;
use crate::control_size::ControlSize;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::lab_states::LabStates;
use crate::run_transport_view::RunTransportView;
use crate::shell_style::ShellStyle;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct BenchBarView;

impl BenchBarView {
    pub(crate) fn key() -> ElementKey {
        ElementKey::named("bench-bar")
    }

    pub(crate) fn panel_key() -> ElementKey {
        Self::key().child("panel")
    }

    pub(crate) fn chip_key(substance_id: &str) -> ElementKey {
        Self::key().child("chip").child(substance_id)
    }

    pub(crate) fn build(
        style: &ShellStyle,
        lab: &Lab,
        inset_right: f32,
        energy_plot: Option<UiRect>,
    ) -> Element<LabMessage> {
        let key = Self::key();

        if lab.run_active() {
            return Self::placed(
                style,
                inset_right,
                Self::panel(style).child(RunTransportView::build(style, lab, energy_plot)),
            );
        }

        let group = Element::container()
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_1)
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("undo"),
                    ControlSize::Small,
                    IconName::Undo2,
                    &lab.text("lab.bench.undo"),
                    LabMessage::Undo,
                ),
                !lab.workspace.can_undo(),
            ))
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("redo"),
                    ControlSize::Small,
                    IconName::Redo2,
                    &lab.text("lab.bench.redo"),
                    LabMessage::Redo,
                ),
                !lab.workspace.can_redo(),
            ))
            .child(Buttons::icon(
                style,
                key.child("clear"),
                ControlSize::Small,
                IconName::Trash2,
                &lab.text("lab.bench.clear"),
                LabMessage::ClearBench,
            ))
            .child(Buttons::icon(
                style,
                key.child("fit"),
                ControlSize::Small,
                IconName::Scan,
                &lab.text("lab.bench.fitView"),
                LabMessage::FitView,
            ));
        let items = Element::container()
            .row()
            .gap(DesignTokens::SPACE_1)
            .max_width(640.0)
            .min_width_zero()
            .shrink(1.0)
            .clip()
            .role(Role::List)
            .children(lab.workspace.entries().iter().map(|item| Self::item(style, lab, item)));
        let bench = Self::panel(style)
            .role(Role::Toolbar)
            .label(lab.text("lab.bench.peek").split(',').next().unwrap_or_default().to_string())
            .child(group)
            .child(Self::separator(style))
            .child(items)
            .child(Self::separator(style))
            .child(Self::peek(style, lab));

        Self::placed(style, inset_right, bench)
    }

    fn panel(style: &ShellStyle) -> Element<LabMessage> {
        let colors = &style.colors;

        Element::container()
            .key(Self::panel_key())
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_3)
            .max_width_percent(1.0)
            .padding(DesignTokens::SPACE_2)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.glass_bg)
                    .border(Border::all(1.0, colors.glass_border))
                    .radius(DesignTokens::RADIUS_XL)
                    .shadows(&style.elevation(4))
                    .glass(),
            )
            .color(colors.text_primary)
    }

    fn placed(style: &ShellStyle, inset_right: f32, panel: Element<LabMessage>) -> Element<LabMessage> {
        Element::container()
            .absolute()
            .inset(None, Some(inset_right), Some(DesignTokens::SPACE_4), Some(0.0))
            .row()
            .justify(JustifyContent::CENTER)
            .padding_axes(0.0, DesignTokens::SPACE_4)
            .transition(style.quick())
            .child(panel)
    }

    fn separator(style: &ShellStyle) -> Element<LabMessage> {
        Element::container()
            .width(1.0)
            .shrink(0.0)
            .align_self(AlignSelf::STRETCH)
            .background(style.colors.border_default)
            .access_hidden()
    }

    fn item(style: &ShellStyle, lab: &Lab, item: &WorkspaceItem) -> Element<LabMessage> {
        let colors = &style.colors;
        let substance = &item.substance;
        let selected = lab.selected_id() == Some(substance.id.as_str());
        let chip_paint = |fill: Rgba, edge: Rgba| {
            Paint::default().background(fill).border(Border::all(1.0, edge)).radius(DesignTokens::RADIUS_FULL)
        };
        let (fill, edge, hover_edge) = if selected {
            (colors.accent_subtle, colors.accent, colors.accent)
        } else {
            (colors.surface_raised, colors.border_default, colors.border_strong)
        };
        let chip = Element::container()
            .key(Self::chip_key(&substance.id))
            .row()
            .center_items()
            .shrink(0.0)
            .gap(DesignTokens::SPACE_1_5)
            .min_height(style.control_height(ControlSize::Small))
            .padding_axes(DesignTokens::SPACE_1, DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(chip_paint(fill, edge))
            .hover(chip_paint(fill, hover_edge))
            .focus_ring(style.focus_ring())
            .color(colors.text_primary)
            .on_click(LabMessage::ToggleSelection(substance.id.clone()))
            .focusable()
            .cursor(CursorIcon::Pointer)
            .role(Role::Button)
            .toggled(selected)
            .label(format!("{} \u{d7}{}", substance.formula, item.count))
            .child(ChemFormulaView::build(
                style,
                &substance.formula,
                0,
                LabStates::shown_state(substance, &lab.state_overrides()),
                style.sans(DesignTokens::TEXT_SM, 1.25),
            ))
            .child(Element::text(
                TextBlock::plain(
                    format!("\u{d7}{}", item.count),
                    style.mono(DesignTokens::TEXT_2XS, 1.25).color(colors.text_tertiary),
                )
                .single_line(),
            ));

        Element::container()
            .row()
            .center_items()
            .shrink(0.0)
            .gap(DesignTokens::SPACE_1)
            .role(Role::ListItem)
            .child(chip)
            .child(Buttons::icon(
                style,
                Self::key().child("remove").child(&substance.id),
                ControlSize::Small,
                IconName::Minus,
                &lab.format("lab.bench.removeOne", &[("name", substance.name.clone().into())]),
                LabMessage::RemoveOne(substance.id.clone()),
            ))
    }

    fn peek(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let count = lab.scored_reactions().len();
        let ready = lab.ready_count();
        let label = lab.format("lab.bench.peek", &[("count", count.into())]);
        let ready_text = (ready > 0).then(|| lab.format("lab.bench.ready", &[("count", ready.into())]));
        let paint = |ring: Option<Rgba>| {
            let paint = Paint::default().background(colors.accent_subtle).radius(DesignTokens::RADIUS_FULL);

            match ring {
                Some(ring) => paint.border(Border::all(1.0, ring)),
                None => paint.border(Border::all(1.0, Rgba::TRANSPARENT)),
            }
        };

        Element::container()
            .key(Self::key().child("peek"))
            .row()
            .center_items()
            .shrink(0.0)
            .gap(DesignTokens::SPACE_2)
            .height(style.control_height(ControlSize::Small))
            .padding_axes(0.0, DesignTokens::SPACE_3)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(paint(None))
            .hover(paint(Some(colors.accent)))
            .focus_ring(
                Paint::default()
                    .shadows(&[BoxShadow::ring(2.0, colors.surface_base), BoxShadow::ring(4.0, colors.accent_ring)]),
            )
            .color(colors.text_primary)
            .on_click(LabMessage::OpenReactions)
            .focusable()
            .cursor(CursorIcon::Pointer)
            .role(Role::Button)
            .label(format!("{label} {}", ready_text.clone().unwrap_or_default()).trim().to_string())
            .child(Element::icon(IconMark::new(IconName::ChevronUp, 14.0).color(colors.accent)))
            .child(Element::text(
                TextBlock::plain(label, style.sans(DesignTokens::TEXT_SM, 1.5).weight(500)).single_line(),
            ))
            .maybe(ready_text.map(|text| {
                Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_SM, 1.5).weight(600)).single_line())
            }))
    }
}
