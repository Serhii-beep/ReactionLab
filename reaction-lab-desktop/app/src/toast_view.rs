use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::AlignItems;
use reaction_lab_ui::{Border, CornerRadii, DesignTokens, Element, IconMark, IconName, LiveRegion, Paint, TextBlock};

use crate::buttons::Buttons;
use crate::control_size::ControlSize;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;
use crate::toast_tone::ToastTone;

pub(crate) struct ToastView;

impl ToastView {
    pub(crate) fn build(style: &ShellStyle, lab: &Lab, window_width: f32) -> Option<Element<LabMessage>> {
        if lab.toasts.items().is_empty() {
            return None;
        }

        let colors = &style.colors;
        let toasts = lab.toasts.items().iter().map(|toast| {
            let (tone, icon) = match toast.tone {
                ToastTone::Info => (colors.info, IconName::Info),
                ToastTone::Success => (colors.success, IconName::Check),
                ToastTone::Warning => (colors.warning, IconName::TriangleAlert),
                ToastTone::Danger => (colors.danger, IconName::CircleAlert),
            };

            Element::container()
                .row()
                .align_items(AlignItems::FLEX_START)
                .gap(DesignTokens::SPACE_2)
                .padding_sides(
                    DesignTokens::SPACE_3,
                    DesignTokens::SPACE_3,
                    DesignTokens::SPACE_3,
                    DesignTokens::SPACE_3 + 2.0,
                )
                .border_width(1.0, 1.0, 1.0, 1.0)
                .paint(
                    Paint::default()
                        .background(colors.surface_overlay)
                        .border(Border::all(1.0, colors.border_default))
                        .radius(DesignTokens::RADIUS_MD)
                        .shadows(&style.elevation(3)),
                )
                .color(colors.text_primary)
                .role(Role::Alert)
                .live(LiveRegion::Polite)
                .label(toast.title.clone())
                .child(
                    Element::container().absolute().inset(Some(-1.0), None, Some(-1.0), Some(-1.0)).width(3.0).paint(
                        Paint::default().background(tone).radii(CornerRadii {
                            top_left: DesignTokens::RADIUS_MD,
                            top_right: 0.0,
                            bottom_right: 0.0,
                            bottom_left: DesignTokens::RADIUS_MD,
                        }),
                    ),
                )
                .child(Element::icon(IconMark::new(icon, 14.0).color(tone)))
                .child(
                    Element::container()
                        .column()
                        .grow(1.0)
                        .min_width_zero()
                        .child(Element::text(TextBlock::plain(
                            toast.title.clone(),
                            style.sans(DesignTokens::TEXT_SM, 1.25).weight(500),
                        )))
                        .maybe(toast.detail.clone().map(|detail| {
                            Element::text(TextBlock::plain(
                                detail,
                                style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary),
                            ))
                            .margin_sides(DesignTokens::SPACE_1, 0.0, 0.0, 0.0)
                        })),
                )
                .child(Buttons::icon(
                    style,
                    reaction_lab_ui::ElementKey::named("toast").indexed(toast.id as usize),
                    ControlSize::Small,
                    IconName::X,
                    &lab.text("lab.reactions.close"),
                    LabMessage::DismissToast(toast.id),
                ))
        });

        Some(
            Element::container()
                .absolute()
                .inset(None, Some(DesignTokens::SPACE_4), Some(DesignTokens::SPACE_4), None)
                .width(384.0_f32.min(window_width - 2.0 * DesignTokens::SPACE_8))
                .column()
                .gap(DesignTokens::SPACE_2)
                .children(toasts),
        )
    }
}
