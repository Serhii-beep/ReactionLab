use std::rc::Rc;

use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::{AlignSelf, JustifyContent};
use reaction_lab_ui::{
    Border, DesignTokens, Element, ElementKey, IconName, Paint, Rgba, TextAlignment, TextBlock, TextField,
};
use winit::window::CursorIcon;

use crate::builder_status::BuilderStatus;
use crate::builder_status_tone::BuilderStatusTone;
use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::chem_formula_view::ChemFormulaView;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::element_tile_view::ElementTileView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::molecule_sketch::MoleculeSketch;
use crate::segmented_view::SegmentedView;
use crate::selected_atom_summary::SelectedAtomSummary;
use crate::shell_style::ShellStyle;
use crate::sketch_selection::SketchSelection;
use crate::spinner_view::SpinnerView;

pub(crate) struct BuilderHudView;

impl BuilderHudView {
    const NAME_WIDTH: f32 = 176.0;
    const UNTIL_DESKTOP_NAME_WIDTH: f32 = 128.0;
    const CHARGE_WIDTH: f32 = 28.0;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("builder-hud")
    }

    pub(crate) fn panel_key() -> ElementKey {
        Self::key().child("panel")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, inset_right: f32) -> Element<LabMessage> {
        let colors = &style.colors;
        let panel = Element::container()
            .key(Self::panel_key())
            .column()
            .gap(DesignTokens::SPACE_2)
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
            .role(Role::Region)
            .label(lab.text("lab.builder.label"))
            .child(Self::tools(style, lab))
            .child(Self::info(style, lab));

        Element::container()
            .key(Self::key())
            .absolute()
            .inset(None, Some(inset_right), Some(DesignTokens::SPACE_4), Some(0.0))
            .row()
            .justify(JustifyContent::CENTER)
            .padding_axes(0.0, DesignTokens::SPACE_4)
            .pointer_through()
            .transition(style.quick())
            .child(panel)
    }

    fn tools(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let builder = &lab.builder;
        let editor = &builder.editor;
        let key = Self::key();
        let elements = Element::container()
            .row()
            .wrapping()
            .center_items()
            .gap(DesignTokens::SPACE_1)
            .role(Role::Group)
            .label(lab.text("lab.builder.elements"))
            .children(lab.buildable_elements().into_iter().map(|element| {
                let pressed = builder.element == element.symbol;
                let label = lab.format("lab.builder.add", &[("name", element.name.clone().into())]);
                let paint = |fill: Rgba| {
                    Paint::default()
                        .background(fill)
                        .border(Border::all(1.0, if pressed { style.colors.accent } else { Rgba::TRANSPARENT }))
                        .radius(DesignTokens::RADIUS_SM)
                };

                Element::container()
                    .key(key.child("element").child(&element.symbol))
                    .row()
                    .centered()
                    .center_items()
                    .padding(DesignTokens::SPACE_0_5)
                    .border_width(1.0, 1.0, 1.0, 1.0)
                    .paint(paint(Rgba::TRANSPARENT))
                    .hover(paint(style.colors.surface_hover))
                    .focus_ring(style.focus_ring())
                    .on_click(LabMessage::BuilderAddElement(element.symbol.clone()))
                    .focusable()
                    .cursor(CursorIcon::Pointer)
                    .role(Role::Button)
                    .toggled(pressed)
                    .label(label.clone())
                    .description(label)
                    .child(ElementTileView::small(style, &element.symbol, element.category).access_hidden())
            }));
        let bond_order = match editor.selection() {
            Some(SketchSelection::Bond(from, to)) => editor.sketch().bond_between(from, to).map(|bond| bond.order),
            _ => None,
        }
        .unwrap_or(editor.bond_order);
        let orders: Vec<(String, LabMessage)> = MoleculeSketch::BOND_ORDERS
            .iter()
            .map(|order| {
                let name = match order {
                    1 => "single",
                    2 => "double",
                    _ => "triple",
                };

                (lab.text(&format!("lab.builder.bonds.{name}")), LabMessage::BuilderBondOrder(*order))
            })
            .collect();
        let connecting = editor.connecting();
        let connect = Buttons::disabled_when(
            Self::toggle_text(
                style,
                key.child("connect"),
                &lab.text("lab.builder.connect"),
                IconName::Link,
                connecting,
                LabMessage::BuilderToggleConnect,
            )
            .description(lab.text("lab.builder.connectHint")),
            !connecting && editor.selected_atom().is_none(),
        );
        let selected =
            SelectedAtomSummary::of(editor.selected_atom(), editor.sketch(), builder.analysis.placed.as_ref());
        let charge = selected.as_ref().map(|atom| {
            Element::container()
                .row()
                .wrapping()
                .center_items()
                .gap(DesignTokens::SPACE_1)
                .role(Role::Group)
                .label(lab.text("lab.builder.charge"))
                .child(Buttons::icon(
                    style,
                    key.child("charge-down"),
                    ControlSize::Small,
                    IconName::Minus,
                    &lab.text("lab.builder.chargeDown"),
                    LabMessage::BuilderChargeShift(-1),
                ))
                .child(
                    Element::text(
                        TextBlock::plain(
                            if atom.charge_text.is_empty() { "0".to_string() } else { atom.charge_text.clone() },
                            style.mono(DesignTokens::TEXT_SM, 1.5).weight(600).color(if atom.inferred {
                                style.colors.text_secondary
                            } else {
                                style.colors.text_primary
                            }),
                        )
                        .aligned(TextAlignment::Center)
                        .single_line(),
                    )
                    .min_width(Self::CHARGE_WIDTH),
                )
                .child(Buttons::icon(
                    style,
                    key.child("charge-up"),
                    ControlSize::Small,
                    IconName::Plus,
                    &lab.text("lab.builder.chargeUp"),
                    LabMessage::BuilderChargeShift(1),
                ))
                .child(Buttons::disabled_when(
                    Buttons::text(
                        style,
                        key.child("charge-auto"),
                        ButtonVariant::Ghost,
                        ControlSize::Small,
                        &lab.text("lab.builder.chargeAuto"),
                        None,
                        LabMessage::BuilderChargeAuto,
                    )
                    .description(lab.text("lab.builder.chargeAutoHint")),
                    !atom.explicit,
                ))
        });

        Element::container()
            .row()
            .wrapping()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .role(Role::Toolbar)
            .label(lab.text("lab.builder.tools"))
            .child(elements)
            .child(Self::separator(style))
            .child(SegmentedView::build(
                style,
                key.child("bond-order"),
                &lab.text("lab.builder.bondOrder"),
                &orders,
                usize::from(bond_order.saturating_sub(1)),
            ))
            .child(connect)
            .maybe(charge.map(|charge| {
                Element::container().row().gap(DesignTokens::SPACE_2).child(Self::separator(style)).child(charge)
            }))
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("delete"),
                    ControlSize::Small,
                    IconName::Trash2,
                    &lab.text("lab.builder.delete"),
                    LabMessage::BuilderDelete,
                ),
                editor.selection().is_none(),
            ))
            .child(
                Buttons::toggle_icon(
                    style,
                    key.child("single-keys"),
                    IconName::Keyboard,
                    &lab.text("lab.builder.singleKeys"),
                    lab.builder_single_keys(),
                    LabMessage::BuilderToggleSingleKeys,
                )
                .description(lab.text("lab.builder.singleKeysHint")),
            )
    }

    fn info(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let builder = &lab.builder;
        let editor = &builder.editor;
        let language = lab.language();
        let key = Self::key();
        let description = builder.description();
        let small = style.sans(DesignTokens::TEXT_XS, 1.5);
        let meta = style.mono(DesignTokens::TEXT_XS, 1.5).color(colors.text_secondary);
        let mut summary = Element::container()
            .row()
            .wrapping()
            .center_items()
            .gap(DesignTokens::SPACE_2)
            .min_height(style.control_height(ControlSize::Small));

        if let Some(hill) = description.and_then(|description| description.hill.clone()).filter(|hill| !hill.is_empty())
        {
            let formula = builder.catalog.found.as_ref().map_or(hill, |found| found.formula.clone());

            summary = summary.child(ChemFormulaView::build(
                style,
                &formula,
                description.map_or(0, |description| description.charge),
                None,
                style.sans(DesignTokens::TEXT_SM, 1.5).weight(600),
            ));

            if let Some(mass) = description.and_then(|description| description.grams_per_mole) {
                summary = summary.child(Element::text(
                    TextBlock::plain(
                        lab.format("lab.builder.mass", &[("mass", DecimalFormat::format(mass, 0, 3, language).into())]),
                        meta,
                    )
                    .single_line(),
                ));
            }
        }

        if let Some(group) = lab.builder_point_group() {
            let mut letters = group.chars();
            let first = letters.next().map(String::from).unwrap_or_default();
            let rest: String = letters.collect();

            summary = summary.child(
                Element::container()
                    .row()
                    .description(lab.text("lab.builder.pointGroup"))
                    .child(Element::text(TextBlock::plain(first, meta).single_line()))
                    .maybe((!rest.is_empty()).then(|| {
                        ChemFormulaView::shifted(
                            &rest,
                            meta.size(meta.size * 0.75),
                            ChemFormulaView::baseline_drop(meta.size, meta.size * 0.75) + 0.25 * meta.size * 0.75,
                        )
                    })),
            );
        }

        if let Some(anchor) = editor.connecting_from() {
            summary = summary.child(Element::text(
                TextBlock::plain(
                    lab.format("lab.builder.connecting", &[("number", (anchor + 1).into())]),
                    small.color(colors.text_secondary),
                )
                .single_line(),
            ));
        }

        match SelectedAtomSummary::of(editor.selected_atom(), editor.sketch(), builder.analysis.placed.as_ref()) {
            Some(atom) => {
                let mut text = lab.format(
                    "lab.builder.atom",
                    &[
                        ("number", atom.number.into()),
                        ("symbol", atom.symbol.clone().into()),
                        ("lonePairs", (atom.lone_pairs as usize).into()),
                    ],
                );

                text.push_str(" \u{b7} ");
                text.push_str(&if atom.neighbors.is_empty() {
                    lab.text("lab.builder.unbonded")
                } else {
                    lab.format("lab.builder.bondedTo", &[("neighbors", atom.neighbors.join(", ").into())])
                });

                if atom.inferred {
                    text.push_str(" \u{b7} ");
                    text.push_str(&lab.text("lab.builder.inferredCharge"));
                }

                summary = summary.child(Element::text(TextBlock::plain(text, small.color(colors.text_secondary))));
            }
            None => {
                if let Some(status) = lab.builder_status() {
                    summary = summary.child(Element::text(TextBlock::plain(
                        Self::status_text(lab, &status),
                        small.color(match status.tone {
                            BuilderStatusTone::Neutral => colors.text_secondary,
                            BuilderStatusTone::Warning => colors.warning,
                            BuilderStatusTone::Danger => colors.danger,
                            BuilderStatusTone::Success => colors.success,
                        }),
                    )));
                }
            }
        }

        if let Some(found) = &builder.catalog.found {
            summary = summary.child(
                Element::container()
                    .padding_axes(0.0, DesignTokens::SPACE_2)
                    .background(colors.accent_subtle)
                    .radius(DesignTokens::RADIUS_FULL)
                    .child(Element::text(
                        TextBlock::plain(
                            lab.format("lab.builder.catalogMatch", &[("name", found.name.clone().into())]),
                            small.weight(500).color(colors.text_primary),
                        )
                        .single_line(),
                    )),
            );
        }

        if lab.builder_busy() {
            let analyzing = !builder.analysis.up_to_date(editor.sketch());

            summary = summary.child(SpinnerView::small(
                style,
                &lab.text(if analyzing { "lab.builder.working" } else { "lab.builder.matching" }),
            ));
        }

        let name = TextField {
            value: builder.name(),
            placeholder: description
                .and_then(|description| description.hill.clone())
                .filter(|hill| !hill.is_empty())
                .unwrap_or_else(|| lab.text("lab.builder.namePlaceholder")),
            style: style.sans(DesignTokens::TEXT_XS, 1.25),
            placeholder_color: colors.text_tertiary,
            caret_color: colors.text_primary,
            selection_color: colors.accent_subtle,
            on_input: Rc::new(LabMessage::BuilderRename),
        };
        let field_paint = |edge: Rgba| {
            Paint::default()
                .background(colors.surface_raised)
                .border(Border::all(1.0, edge))
                .radius(DesignTokens::RADIUS_SM)
        };
        let actions = Element::container()
            .row()
            .wrapping()
            .center_items()
            .gap(DesignTokens::SPACE_1)
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("undo"),
                    ControlSize::Small,
                    IconName::Undo2,
                    &lab.text("lab.builder.undo"),
                    LabMessage::BuilderUndo,
                ),
                !editor.can_undo(),
            ))
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("redo"),
                    ControlSize::Small,
                    IconName::Redo2,
                    &lab.text("lab.builder.redo"),
                    LabMessage::BuilderRedo,
                ),
                !editor.can_redo(),
            ))
            .child(Buttons::icon(
                style,
                key.child("new"),
                ControlSize::Small,
                IconName::FilePlus,
                &lab.text("lab.builder.new"),
                LabMessage::BuilderNew,
            ))
            .child(Buttons::disabled_when(
                Buttons::icon(
                    style,
                    key.child("fill"),
                    ControlSize::Small,
                    IconName::WandSparkles,
                    &lab.text("lab.builder.fillHydrogens"),
                    LabMessage::BuilderFillHydrogens,
                ),
                builder.incomplete_atoms() == 0,
            ))
            .child(Buttons::disabled_when(
                Buttons::toggle_icon(
                    style,
                    key.child("symmetry"),
                    IconName::Axis3d,
                    &lab.text("lab.builder.symmetry"),
                    builder.show_symmetry,
                    LabMessage::BuilderToggleSymmetry,
                ),
                lab.builder_point_group().is_none(),
            ))
            .child(Self::separator(style))
            .child(
                Element::field(name)
                    .key(key.child("name"))
                    .width(if style.until_desktop { Self::UNTIL_DESKTOP_NAME_WIDTH } else { Self::NAME_WIDTH })
                    .height(style.control_height(ControlSize::Small))
                    .padding_axes(0.0, DesignTokens::SPACE_2)
                    .border_width(1.0, 1.0, 1.0, 1.0)
                    .paint(field_paint(colors.border_default))
                    .hover(field_paint(colors.border_strong))
                    .focus_ring(style.focus_ring().border(Border::all(1.0, colors.accent)))
                    .color(colors.text_primary)
                    .transition(style.quick())
                    .focusable()
                    .cursor(CursorIcon::Text)
                    .role(Role::TextInput)
                    .label(lab.text("lab.builder.name")),
            )
            .child(Buttons::disabled_when(
                Buttons::text(
                    style,
                    key.child("save"),
                    ButtonVariant::Secondary,
                    ControlSize::Small,
                    &lab.text("lab.builder.save"),
                    Some(IconName::Save),
                    LabMessage::BuilderSave,
                ),
                !builder.can_save(),
            ))
            .maybe(builder.editing_id().map(|_| {
                Buttons::text(
                    style,
                    key.child("forget"),
                    ButtonVariant::Ghost,
                    ControlSize::Small,
                    &lab.text("lab.builder.forget"),
                    None,
                    LabMessage::BuilderForget,
                )
            }))
            .child(Buttons::disabled_when(
                Buttons::text(
                    style,
                    key.child("place"),
                    ButtonVariant::Primary,
                    ControlSize::Small,
                    &lab.text("lab.builder.place"),
                    Some(IconName::FlaskConical),
                    LabMessage::BuilderPlace,
                )
                .description(lab.text("lab.builder.placeHint")),
                !builder.can_place(),
            ))
            .child(Buttons::text(
                style,
                key.child("done"),
                ButtonVariant::Ghost,
                ControlSize::Small,
                &lab.text("lab.builder.done"),
                None,
                LabMessage::CloseBuilder,
            ));

        Element::container()
            .row()
            .wrapping()
            .center_items()
            .space_between()
            .gap(DesignTokens::SPACE_2)
            .padding_sides(DesignTokens::SPACE_2, 0.0, 0.0, 0.0)
            .border_width(1.0, 0.0, 0.0, 0.0)
            .paint(Paint::default().border(Border::top(1.0, colors.border_subtle)))
            .child(summary)
            .child(actions)
    }

    pub(crate) fn status_text(lab: &Lab, status: &BuilderStatus) -> String {
        let key = format!("lab.builder.status.{}", status.key);

        match (status.count, &status.charge) {
            (Some(count), _) => lab.format(&key, &[("count", count.into())]),
            (None, Some(charge)) => lab.format(&key, &[("charge", charge.clone().into())]),
            (None, None) => lab.text(&key),
        }
    }

    fn toggle_text(
        style: &ShellStyle,
        key: ElementKey,
        label: &str,
        icon: IconName,
        pressed: bool,
        message: LabMessage,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let button = Buttons::text(style, key, ButtonVariant::Ghost, ControlSize::Small, label, Some(icon), message)
            .toggled(pressed);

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

    fn separator(style: &ShellStyle) -> Element<LabMessage> {
        Element::container()
            .width(1.0)
            .shrink(0.0)
            .align_self(AlignSelf::STRETCH)
            .background(style.colors.border_default)
            .access_hidden()
    }
}
