use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::style_helpers::{fr, length, minmax};
use reaction_lab_ui::taffy::{AlignItems, TrackSizingFunction};
use reaction_lab_ui::{BoxShadow, DesignTokens, Element, ElementKey, Paint, Rgba, TextBlock};
use winit::keyboard::NamedKey;
use winit::window::CursorIcon;

use crate::element_category::ElementCategory;
use crate::element_detail_view::ElementDetailView;
use crate::element_tile_view::ElementTileView;
use crate::grid_step::GridStep;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::periodic_cell::PeriodicCell;
use crate::sheet_view::SheetView;
use crate::shell_style::ShellStyle;

pub(crate) struct PeriodicTableView;

impl PeriodicTableView {
    const CELL_HEIGHT: f32 = 44.0;
    const DETAIL_WIDTH: f32 = 272.0;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("periodic-table")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, portrait: bool) -> Element<LabMessage> {
        let colors = &style.colors;
        let cells = lab.periodic_cells();
        let focusable = lab.table_element.clone().or_else(|| cells.first().map(|cell| cell.symbol.clone()));
        let columns: Vec<TrackSizingFunction> = (0..18).map(|_| minmax(length(0.0), fr(1.0))).collect();
        let rows: Vec<TrackSizingFunction> = (0..10)
            .map(|row| if row == 7 { length(DesignTokens::SPACE_3) } else { length(Self::CELL_HEIGHT) })
            .collect();
        let grid = Element::container()
            .key(Self::key().child("grid"))
            .grid(columns, rows)
            .gaps(3.0, 3.0)
            .padding(DesignTokens::SPACE_1)
            .role(Role::Group)
            .label(lab.text("lab.table.label"))
            .on_key(|press| {
                let step = if press.is_named(NamedKey::ArrowLeft) {
                    GridStep::Left
                } else if press.is_named(NamedKey::ArrowRight) {
                    GridStep::Right
                } else if press.is_named(NamedKey::ArrowUp) {
                    GridStep::Up
                } else if press.is_named(NamedKey::ArrowDown) {
                    GridStep::Down
                } else if press.is_named(NamedKey::Home) {
                    GridStep::RowStart
                } else if press.is_named(NamedKey::End) {
                    GridStep::RowEnd
                } else {
                    return None;
                };

                Some(LabMessage::StepElement(step))
            })
            .children(cells.iter().map(|cell| Self::cell(style, lab, cell, focusable.as_deref(), portrait)));
        let legend = Element::container()
            .row()
            .wrapping()
            .gaps(DesignTokens::SPACE_2, DesignTokens::SPACE_4)
            .role(Role::List)
            .children(ElementCategory::LEGEND.into_iter().map(|category| {
                Element::container()
                    .row()
                    .center_items()
                    .gap(DesignTokens::SPACE_2)
                    .color(colors.text_secondary)
                    .role(Role::ListItem)
                    .child(ElementTileView::small(style, "", category))
                    .child(Element::text(
                        TextBlock::plain(
                            lab.text(&format!("lab.table.categories.{}", category.key())),
                            style.sans(DesignTokens::TEXT_2XS, 1.5),
                        )
                        .single_line(),
                    ))
            }));
        let main = Element::container().column().gap(DesignTokens::SPACE_3).min_width_zero().child(grid).child(legend);
        let side = match lab.table_selection() {
            Some(element) => ElementDetailView::build(style, lab, element),
            None => Element::text(TextBlock::plain(
                lab.text("lab.table.hint"),
                style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_tertiary),
            ))
            .padding(DesignTokens::SPACE_3),
        };
        let body_columns: Vec<TrackSizingFunction> = if style.until_desktop {
            vec![minmax(length(0.0), fr(1.0))]
        } else {
            vec![minmax(length(0.0), fr(1.0)), length(Self::DETAIL_WIDTH)]
        };
        let body = Element::container()
            .grid(body_columns, Vec::new())
            .align_items(AlignItems::STRETCH)
            .gap(DesignTokens::SPACE_4)
            .scroll_vertically()
            .child(main)
            .child(side);

        SheetView::bottom(
            style,
            Self::key(),
            &lab.text("lab.table.label"),
            &lab.text("lab.table.close"),
            LabMessage::CloseTable,
            body,
        )
    }

    fn cell(
        style: &ShellStyle,
        lab: &Lab,
        cell: &PeriodicCell,
        focusable: Option<&str>,
        portrait: bool,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let fill = colors.category(cell.category);
        let brighter = Rgba {
            red: (fill.red * 1.06).min(1.0),
            green: (fill.green * 1.06).min(1.0),
            blue: (fill.blue * 1.06).min(1.0),
            alpha: fill.alpha,
        };
        let selected = lab.table_element.as_deref() == Some(cell.symbol.as_str());
        let rings = if selected {
            vec![BoxShadow::ring(2.0, colors.surface_panel), BoxShadow::ring(4.0, colors.accent)]
        } else {
            Vec::new()
        };
        let paint = |color: Rgba| Paint::default().background(color).radius(DesignTokens::RADIUS_XS).shadows(&rings);
        let number = (!portrait).then(|| {
            Element::text(
                TextBlock::plain(cell.atomic_number.to_string(), style.mono(DesignTokens::TEXT_2XS, 1.5).weight(400))
                    .single_line(),
            )
            .absolute()
            .inset(Some(2.0), None, None, Some(3.0))
            .opacity(0.62)
        });
        let mut element = Element::container()
            .key(Self::key().child("cell").child(&cell.symbol))
            .grid_cell(cell.column as i16, cell.grid_row as i16)
            .min_width_zero()
            .center_items()
            .centered()
            .paint(paint(fill))
            .hover(paint(brighter))
            .focus_ring(style.focus_ring())
            .color(colors.cat_ink)
            .transition(style.quick())
            .on_click(LabMessage::PickElement(cell.symbol.clone()))
            .cursor(CursorIcon::Pointer)
            .role(reaction_lab_ui::accesskit::Role::Button)
            .label(format!("{} {}", cell.symbol, cell.name))
            .toggled(selected)
            .maybe(number)
            .child(Element::text(
                TextBlock::plain(
                    cell.symbol.clone(),
                    style.sans(DesignTokens::TEXT_SM, 1.5).weight(600).letter_spacing(DesignTokens::TRACKING_TIGHT),
                )
                .single_line(),
            ));

        if focusable == Some(cell.symbol.as_str()) {
            element = element.focusable();
        }

        if selected {
            element = element.layer();
        }

        element
    }
}
