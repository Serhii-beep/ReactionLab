use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, CornerRadii, DesignTokens, Element, ElementKey, Paint};
use winit::keyboard::{Key, NamedKey};
use winit::window::CursorIcon;

use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;
use crate::slider_setting::SliderSetting;

pub(crate) struct SliderView;

impl SliderView {
    const HEIGHT: f32 = 16.0;
    const TRACK_HEIGHT: f32 = 4.0;
    const THUMB: f32 = 14.0;
    const PAGE_SHARE: f64 = 0.1;

    pub(crate) fn build(
        style: &ShellStyle,
        key: ElementKey,
        label: &str,
        value_text: &str,
        setting: SliderSetting,
        disabled: bool,
        changed: fn(f64) -> LabMessage,
    ) -> Element<LabMessage> {
        let colors = &style.colors;
        let SliderSetting { value, minimum, maximum, step } = setting;
        let current = Self::snapped(value, minimum, maximum, step);
        let fraction = if maximum > minimum { ((current - minimum) / (maximum - minimum)) as f32 } else { 0.0 };
        let track_radius = Self::TRACK_HEIGHT / 2.0;
        let track = Element::container()
            .absolute()
            .inset(Some((Self::HEIGHT - Self::TRACK_HEIGHT) / 2.0), Some(0.0), None, Some(0.0))
            .height(Self::TRACK_HEIGHT)
            .background(colors.surface_active)
            .radius(track_radius)
            .child(Element::container().width_percent(fraction).fill_height().paint(
                Paint::default().background(colors.accent).radii(CornerRadii {
                    top_left: track_radius,
                    top_right: 0.0,
                    bottom_right: 0.0,
                    bottom_left: track_radius,
                }),
            ));
        let thumb = Element::container()
            .absolute()
            .inset(Some((Self::HEIGHT - Self::THUMB) / 2.0), None, None, None)
            .left_percent(fraction)
            .margin_sides(0.0, 0.0, 0.0, -fraction * Self::THUMB)
            .size(Self::THUMB, Self::THUMB)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.surface_raised)
                    .border(Border::all(1.0, colors.accent))
                    .radius(DesignTokens::RADIUS_FULL)
                    .shadows(&style.elevation(1)),
            )
            .parent_focus_ring(style.focus_ring());
        let slider = Element::container()
            .key(key)
            .height(Self::HEIGHT)
            .grow(1.0)
            .min_width_zero()
            .focusable()
            .cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
            .role(Role::Slider)
            .label(label)
            .value(value_text)
            .numeric(current, minimum, maximum, step)
            .child(track)
            .child(thumb);

        if disabled {
            return slider.disabled(true).opacity(0.5);
        }

        slider
            .on_slide(Self::THUMB / 2.0, move |fraction, _| {
                changed(Self::snapped(minimum + f64::from(fraction) * (maximum - minimum), minimum, maximum, step))
            })
            .on_key(move |press| {
                let page = ((maximum - minimum) * Self::PAGE_SHARE).max(step);
                let target = match &press.key {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => current + step,
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => current - step,
                    Key::Named(NamedKey::PageUp) => current + page,
                    Key::Named(NamedKey::PageDown) => current - page,
                    Key::Named(NamedKey::Home) => minimum,
                    Key::Named(NamedKey::End) => maximum,
                    _ => return None,
                };

                Some(changed(Self::snapped(target, minimum, maximum, step)))
            })
    }

    pub(crate) fn snapped(value: f64, minimum: f64, maximum: f64, step: f64) -> f64 {
        if step <= 0.0 || maximum <= minimum {
            return value.clamp(minimum, maximum.max(minimum));
        }

        let steps = ((value.clamp(minimum, maximum) - minimum) / step).round();
        let snapped = minimum + steps * step;

        if snapped > maximum { snapped - step } else { snapped }
    }
}
