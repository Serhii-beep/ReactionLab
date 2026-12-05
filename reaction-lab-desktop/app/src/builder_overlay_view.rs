use reaction_lab_ui::{Border, DesignTokens, Drawing, DrawingShape, Element, Paint, PathStep, ShapeStroke, TextBlock};

use crate::border_dash::BorderDash;
use crate::builder_overlay::BuilderOverlay;
use crate::dashed_outline_view::DashedOutlineView;
use crate::lab_message::LabMessage;
use crate::ring_placement::RingPlacement;
use crate::shell_style::ShellStyle;

pub(crate) struct BuilderOverlayView;

impl BuilderOverlayView {
    const RING: f32 = 2.0;
    const ANCHOR_LINE: f32 = 1.0;
    const HOVER_OPACITY: f32 = 0.7;
    const BADGE_HEIGHT: f32 = 15.75;

    pub(crate) fn build(style: &ShellStyle, overlay: &BuilderOverlay) -> Element<LabMessage> {
        let colors = &style.colors;
        let placed = |ring: RingPlacement| {
            Element::container()
                .absolute()
                .inset(Some(ring.top), None, None, Some(ring.left))
                .size(ring.diameter, ring.diameter)
        };
        let selection = overlay.selection.map(|ring| {
            placed(ring).paint(
                Paint::default().border(Border::all(Self::RING, colors.accent)).radius(DesignTokens::RADIUS_FULL),
            )
        });
        let anchor = overlay.anchor.map(|ring| {
            placed(ring)
                .paint(
                    Paint::default()
                        .border(Border::all(Self::ANCHOR_LINE, colors.accent))
                        .radius(DesignTokens::RADIUS_FULL),
                )
                .child(
                    Element::container().absolute().inset(Some(2.0), Some(2.0), Some(2.0), Some(2.0)).paint(
                        Paint::default()
                            .border(Border::all(Self::ANCHOR_LINE, colors.accent))
                            .radius(DesignTokens::RADIUS_FULL),
                    ),
                )
        });
        let hover = overlay.hover.map(|ring| {
            let radius = ring.diameter / 2.0;

            placed(ring).child(
                Element::drawing(Drawing::new(
                    ring.diameter,
                    ring.diameter,
                    vec![DrawingShape::stroked(
                        vec![PathStep::Circle { left: radius, top: radius, radius: radius - Self::RING / 2.0 }],
                        ShapeStroke::new(
                            colors.accent_hover.with_alpha(colors.accent_hover.alpha * Self::HOVER_OPACITY),
                            Self::RING,
                        )
                        .dashed(&BorderDash::pattern(
                            std::f32::consts::PI * (ring.diameter - Self::RING),
                            Self::RING,
                            false,
                        )),
                    )],
                ))
                .fill_width()
                .fill_height(),
            )
        });
        let badges = overlay.charges.iter().map(|badge| {
            let frame = Element::container()
                .absolute()
                .inset(Some(badge.top), None, None, Some(badge.left))
                .padding_axes(0.0, DesignTokens::SPACE_1)
                .border_width(1.0, 1.0, 1.0, 1.0)
                .background(colors.surface_raised)
                .radius(DesignTokens::RADIUS_FULL)
                .child(Element::text(
                    TextBlock::plain(
                        badge.text.clone(),
                        style.mono(DesignTokens::TEXT_2XS, 1.25).weight(600).color(colors.text_primary),
                    )
                    .single_line(),
                ));

            if badge.inferred {
                frame.child(DashedOutlineView::build(colors.border_default, Self::BADGE_HEIGHT / 2.0))
            } else {
                frame.paint(
                    Paint::default()
                        .background(colors.surface_raised)
                        .border(Border::all(1.0, colors.border_default))
                        .radius(DesignTokens::RADIUS_FULL),
                )
            }
        });

        Element::container()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .clip()
            .pointer_through()
            .access_hidden()
            .maybe(selection)
            .maybe(anchor)
            .maybe(hover)
            .children(badges)
    }
}
