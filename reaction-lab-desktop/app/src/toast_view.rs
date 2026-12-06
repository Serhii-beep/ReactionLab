use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::{AlignItems, AlignSelf};
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, IconMark, IconName, LiveRegion, Paint, TextBlock};

use crate::buttons::Buttons;
use crate::control_size::ControlSize;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;
use crate::toast_accent::ToastAccent;
use crate::toast_tone::ToastTone;

pub(crate) struct ToastView;

impl ToastView {
    const ACCENT_WIDTH: f32 = 3.0;
    const BORDER_WIDTH: f32 = 1.0;
    const PROGRESS_HEIGHT: f32 = 4.0;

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
                    DesignTokens::SPACE_3 + Self::ACCENT_WIDTH - Self::BORDER_WIDTH,
                )
                .border_width(Self::BORDER_WIDTH, Self::BORDER_WIDTH, Self::BORDER_WIDTH, Self::BORDER_WIDTH)
                .paint(
                    Paint::default()
                        .background(colors.surface_overlay)
                        .border(Border::all(Self::BORDER_WIDTH, colors.border_default))
                        .radius(DesignTokens::RADIUS_MD)
                        .shadows(&style.elevation(3)),
                )
                .color(colors.text_primary)
                .role(Role::Alert)
                .live(LiveRegion::Polite)
                .label(toast.title.clone())
                .child(
                    Element::drawing(ToastAccent::corner(
                        DesignTokens::RADIUS_MD,
                        Self::ACCENT_WIDTH,
                        Self::BORDER_WIDTH,
                        tone,
                        false,
                    ))
                    .absolute()
                    .inset(Some(-Self::BORDER_WIDTH), None, None, Some(-Self::BORDER_WIDTH))
                    .size(DesignTokens::RADIUS_MD, DesignTokens::RADIUS_MD),
                )
                .child(
                    Element::container()
                        .absolute()
                        .inset(
                            Some(DesignTokens::RADIUS_MD - Self::BORDER_WIDTH),
                            None,
                            Some(DesignTokens::RADIUS_MD - Self::BORDER_WIDTH),
                            Some(-Self::BORDER_WIDTH),
                        )
                        .width(Self::ACCENT_WIDTH)
                        .background(tone),
                )
                .child(
                    Element::drawing(ToastAccent::corner(
                        DesignTokens::RADIUS_MD,
                        Self::ACCENT_WIDTH,
                        Self::BORDER_WIDTH,
                        tone,
                        true,
                    ))
                    .absolute()
                    .inset(None, None, Some(-Self::BORDER_WIDTH), Some(-Self::BORDER_WIDTH))
                    .size(DesignTokens::RADIUS_MD, DesignTokens::RADIUS_MD),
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
                        }))
                        .maybe(toast.progress.map(|progress| {
                            Element::container()
                                .key(ElementKey::named("toast-progress").indexed(toast.id as usize))
                                .height(Self::PROGRESS_HEIGHT)
                                .margin_sides(DesignTokens::SPACE_2, 0.0, 0.0, 0.0)
                                .radius(DesignTokens::RADIUS_FULL)
                                .background(colors.border_default)
                                .clip()
                                .role(Role::ProgressIndicator)
                                .label(toast.title.clone())
                                .numeric(f64::from(progress) * 100.0, 0.0, 100.0, 1.0)
                                .child(
                                    Element::container()
                                        .width_percent(progress)
                                        .fill_height()
                                        .radius(DesignTokens::RADIUS_FULL)
                                        .background(tone),
                                )
                        }))
                        .maybe(toast.action.as_ref().map(|action| {
                            Buttons::text(
                                style,
                                ElementKey::named("toast-action").indexed(toast.id as usize).child(action.name),
                                action.variant,
                                ControlSize::Small,
                                &action.label,
                                None,
                                action.message.clone(),
                            )
                            .align_self(AlignSelf::FLEX_START)
                            .margin_sides(DesignTokens::SPACE_2, 0.0, 0.0, 0.0)
                        })),
                )
                .child(Buttons::icon(
                    style,
                    ElementKey::named("toast").indexed(toast.id as usize),
                    ControlSize::Small,
                    IconName::X,
                    &toast.dismiss_label.clone().unwrap_or_else(|| lab.text("lab.reactions.close")),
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
