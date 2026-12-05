use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::TrackSizingFunction;
use reaction_lab_ui::taffy::style_helpers::{fr, length, minmax};
use reaction_lab_ui::{Border, DesignTokens, Element, IconMark, IconName, Paint, TextBlock};
use winit::window::CursorIcon;

use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::chem_formula_view::ChemFormulaView;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::element_summary::ElementSummary;
use crate::element_tile_view::ElementTileView;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::periodic_table_view::PeriodicTableView;
use crate::shell_style::ShellStyle;

pub(crate) struct ElementDetailView;

impl ElementDetailView {
    const SKELETON_ROWS: usize = 4;
    const SCROLLBAR_GUTTER: f32 = 11.0;

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, element: &ElementSummary) -> Element<LabMessage> {
        let colors = &style.colors;
        let language = lab.language();
        let fact = |label: String, value: String| {
            Element::container()
                .column()
                .gap(1.0)
                .min_width_zero()
                .child(Element::text(
                    TextBlock::plain(value, style.mono(DesignTokens::TEXT_SM, 1.5).weight(500).tabular()).single_line(),
                ))
                .child(Element::text(
                    TextBlock::plain(label, style.sans(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary))
                        .single_line(),
                ))
        };
        let columns: Vec<TrackSizingFunction> = vec![minmax(length(0.0), fr(1.0)), minmax(length(0.0), fr(1.0))];
        let facts = Element::container()
            .grid(columns, Vec::new())
            .gap(DesignTokens::SPACE_2)
            .child(fact(lab.text("lab.table.atomicNumber"), element.atomic_number.to_string()))
            .child(fact(lab.text("lab.table.mass"), DecimalFormat::format(element.mass, 0, 3, language)))
            .child(fact(
                lab.text("lab.table.electronegativity"),
                element
                    .electronegativity
                    .map_or_else(|| "-".to_string(), |value| DecimalFormat::format(value, 2, 2, language)),
            ))
            .child(fact(
                lab.text("lab.table.position"),
                format!(
                    "{} \u{b7} {}",
                    element.period,
                    element.group.map_or_else(|| "-".to_string(), |group| group.to_string())
                ),
            ));
        let head = Element::container()
            .row()
            .center_items()
            .gap(DesignTokens::SPACE_3)
            .child(ElementTileView::large(style, &element.symbol, element.category))
            .child(
                Element::container()
                    .column()
                    .child(Element::text(TextBlock::plain(
                        element.name.clone(),
                        style.sans(DesignTokens::TEXT_MD, 1.5).weight(600).color(colors.text_primary),
                    )))
                    .child(Element::text(TextBlock::plain(
                        lab.text(&format!("lab.table.categories.{}", element.category.key())),
                        style.sans(DesignTokens::TEXT_2XS, 1.5).color(colors.text_tertiary),
                    ))),
            );
        let heading = Element::text(TextBlock::plain(
            lab.text("lab.table.build").to_uppercase(),
            style
                .mono(DesignTokens::TEXT_2XS, 1.5)
                .letter_spacing(DesignTokens::TRACKING_WIDE)
                .color(colors.text_tertiary),
        ));
        let listing = &lab.element_listing;
        let note = |key: &str| {
            Element::text(TextBlock::plain(
                lab.text(key),
                style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_tertiary),
            ))
        };
        let rows = if listing.is_loading() && listing.items().is_empty() {
            Element::container().column().gap(DesignTokens::SPACE_1).children((0..Self::SKELETON_ROWS).map(|_| {
                Element::container()
                    .height(style.control_height(ControlSize::Small))
                    .background(colors.surface_hover)
                    .radius(DesignTokens::RADIUS_SM)
            }))
        } else if listing.items().is_empty() && listing.unavailable() {
            note("lab.table.unavailable")
        } else if listing.items().is_empty() {
            note("lab.table.none")
        } else {
            Element::container()
                .column()
                .gap(DesignTokens::SPACE_1)
                .role(Role::List)
                .children(listing.items().iter().map(|substance| {
                    let paint = |edge| {
                        Paint::default()
                            .background(colors.surface_raised)
                            .border(Border::all(1.0, edge))
                            .radius(DesignTokens::RADIUS_SM)
                    };

                    Element::container()
                        .key(PeriodicTableView::key().child("substance").child(&substance.id))
                        .row()
                        .center_items()
                        .gap(DesignTokens::SPACE_2)
                        .fill_width()
                        .height(style.control_height(ControlSize::Small))
                        .padding_axes(0.0, DesignTokens::SPACE_2)
                        .border_width(1.0, 1.0, 1.0, 1.0)
                        .paint(paint(colors.border_subtle))
                        .hover(paint(colors.accent))
                        .focus_ring(style.focus_ring())
                        .color(colors.text_primary)
                        .on_click(LabMessage::AddSubstance(substance.clone()))
                        .focusable()
                        .cursor(CursorIcon::Pointer)
                        .role(Role::Button)
                        .label(format!("{} {}", substance.formula, substance.name))
                        .child(ChemFormulaView::build(
                            style,
                            &substance.formula,
                            0,
                            substance.state_at_room_temperature,
                            style.sans(DesignTokens::TEXT_SM, 1.5),
                        ))
                        .child(
                            Element::text(
                                TextBlock::plain(
                                    substance.name.clone(),
                                    style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_tertiary),
                                )
                                .ellipsized(),
                            )
                            .grow(1.0)
                            .min_width_zero(),
                        )
                        .child(Element::icon(IconMark::new(IconName::Plus, 14.0)))
                }))
                .maybe(listing.has_more().then(|| {
                    Buttons::text(
                        style,
                        PeriodicTableView::key().child("more"),
                        ButtonVariant::Secondary,
                        ControlSize::Small,
                        &lab.text("lab.table.more"),
                        None,
                        LabMessage::MoreElementSubstances,
                    )
                    .align_self(reaction_lab_ui::taffy::AlignSelf::FLEX_START)
                }))
        };

        let detail = Element::container()
            .column()
            .gap(DesignTokens::SPACE_3)
            .padding(DesignTokens::SPACE_3)
            .shrink(0.0)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.surface_base)
                    .border(Border::all(1.0, colors.border_subtle))
                    .radius(DesignTokens::RADIUS_MD),
            )
            .child(head)
            .child(facts)
            .child(heading)
            .child(rows);

        Element::container()
            .min_width_zero()
            .height(0.0)
            .min_height_percent(1.0)
            .padding_sides(0.0, Self::SCROLLBAR_GUTTER, 0.0, 0.0)
            .scroll_vertically()
            .child(detail)
    }
}
