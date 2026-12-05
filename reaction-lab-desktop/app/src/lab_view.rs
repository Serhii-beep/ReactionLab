use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{DesignTokens, Element, ElementKey, IconName, LiveRegion, Paint};

use crate::about_sheet_view::AboutSheetView;
use crate::bench_bar_view::BenchBarView;
use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::command_bar_view::CommandBarView;
use crate::control_size::ControlSize;
use crate::empty_state_view::EmptyStateView;
use crate::lab::Lab;
use crate::lab_frame::LabFrame;
use crate::lab_message::LabMessage;
use crate::menus_view::MenusView;
use crate::object_hud_view::ObjectHudView;
use crate::palette_view::PaletteView;
use crate::periodic_table_view::PeriodicTableView;
use crate::reactions_sheet_view::ReactionsSheetView;
use crate::shell_style::ShellStyle;
use crate::toast_view::ToastView;

pub(crate) struct LabView;

impl LabView {
    const PORTRAIT_WIDTH: f32 = 1024.0;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("laboratory")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, frame: &LabFrame) -> Element<LabMessage> {
        if frame.width < ShellStyle::COMPACT_WIDTH {
            return Element::container()
                .size(frame.width, frame.height)
                .center_items()
                .centered()
                .background(style.colors.surface_void)
                .color(style.colors.text_primary)
                .child(EmptyStateView::build(
                    style,
                    IconName::Monitor,
                    false,
                    &lab.text("app.compact.heading"),
                    Some(&lab.text("app.compact.description")),
                    Vec::new(),
                ));
        }

        let colors = &style.colors;
        let inset_right = if lab.about_open { DesignTokens::SHEET_INLINE_SIZE.min(frame.width) } else { 0.0 };
        let viewport = if lab.workspace.is_empty() {
            Element::container()
                .key(Self::key())
                .column()
                .grow(1.0)
                .min_height_zero()
                .role(Role::Main)
                .child(Element::container().grow(1.0).center_items().centered().child(EmptyStateView::build(
                    style,
                    IconName::FlaskConical,
                    false,
                    &lab.text("lab.empty.heading"),
                    Some(&lab.text("lab.empty.description")),
                    vec![Buttons::text(
                        style,
                        Self::key().child("search"),
                        ButtonVariant::Primary,
                        ControlSize::Medium,
                        &lab.text("lab.empty.search"),
                        None,
                        LabMessage::OpenPalette,
                    )],
                )))
                .child(Element::container().grow(1.0).center_items().centered().child(Buttons::text(
                    style,
                    Self::key().child("table"),
                    ButtonVariant::Secondary,
                    ControlSize::Medium,
                    &lab.text("lab.empty.table"),
                    None,
                    LabMessage::OpenTable,
                )))
        } else {
            Element::container()
                .key(Self::key())
                .grow(1.0)
                .min_height_zero()
                .role(Role::Main)
                .maybe(frame.hud.and_then(|placement| ObjectHudView::build(style, lab, placement)))
                .child(BenchBarView::build(style, lab, inset_right))
        };
        let sheet = if lab.about_open {
            Some(AboutSheetView::build(style, lab))
        } else if lab.table_open {
            Some(PeriodicTableView::build(style, lab, frame.width < Self::PORTRAIT_WIDTH))
        } else if lab.reactions_open {
            Some(ReactionsSheetView::build(style, lab, frame.height))
        } else {
            None
        };

        Element::container()
            .key(ElementKey::named("root"))
            .size(frame.width, frame.height)
            .column()
            .color(colors.text_primary)
            .child(CommandBarView::build(style, lab))
            .child(viewport)
            .maybe(sheet.map(|sheet| sheet.layer()))
            .maybe(lab.palette_open.then(|| PaletteView::build(style, lab, frame.height).layer()))
            .maybe(MenusView::build(style, lab, frame.language_rect, frame.theme_rect, frame.width).map(Element::layer))
            .maybe(ToastView::build(style, lab, frame.width).map(Element::layer))
            .child(
                Element::container()
                    .absolute()
                    .size(0.0, 0.0)
                    .paint(Paint::default())
                    .role(Role::Status)
                    .live(LiveRegion::Polite)
                    .label(lab.announcement.clone()),
            )
    }
}
