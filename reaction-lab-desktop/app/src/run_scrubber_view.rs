use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, CornerRadii, DesignTokens, Element, ElementKey, Paint, TextBlock};
use winit::keyboard::{Key, NamedKey};
use winit::window::CursorIcon;

use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::reaction_timeline::ReactionTimeline;
use crate::run_status::RunStatus;
use crate::shell_style::ShellStyle;

pub(crate) struct RunScrubberView;

impl RunScrubberView {
    const TRACK_HEIGHT: f32 = 4.0;
    const TICK_HEIGHT: f32 = 12.0;
    const STEP_SECONDS: f64 = 0.01;
    const PAGE_SHARE: f64 = 0.1;
    const BOUNDARY_TOLERANCE: f64 = 0.001;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("run-scrubber")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab, thumb: f32) -> Element<LabMessage> {
        let colors = &style.colors;
        let run = &lab.run;
        let timeline = run.timeline;
        let duration = timeline.duration_seconds;
        let elapsed = run.elapsed_seconds.clamp(0.0, duration);
        let fraction = if duration > 0.0 { (elapsed / duration) as f32 } else { 0.0 };
        let disabled = run.status == RunStatus::Preparing;
        let height = style.control_height(crate::control_size::ControlSize::Small);
        let track_radius = Self::TRACK_HEIGHT / 2.0;
        let track = Element::container()
            .absolute()
            .inset(Some((height - Self::TRACK_HEIGHT) / 2.0), Some(0.0), None, Some(0.0))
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
        let ticks = timeline.phases[1..].iter().map(|phase| {
            let share = (phase.start_seconds / duration) as f32;

            Element::container()
                .absolute()
                .inset(Some((height - Self::TICK_HEIGHT) / 2.0), None, None, None)
                .left_percent(share)
                .margin_sides(0.0, 0.0, 0.0, thumb / 2.0 - share * thumb - 0.5)
                .size(1.0, Self::TICK_HEIGHT)
                .background(colors.border_strong)
        });
        let thumb_element = Element::container()
            .absolute()
            .inset(Some((height - thumb) / 2.0), None, None, None)
            .left_percent(fraction)
            .margin_sides(0.0, 0.0, 0.0, -fraction * thumb)
            .size(thumb, thumb)
            .border_width(1.0, 1.0, 1.0, 1.0)
            .paint(
                Paint::default()
                    .background(colors.surface_raised)
                    .border(Border::all(1.0, colors.accent))
                    .radius(DesignTokens::RADIUS_FULL)
                    .shadows(&style.elevation(1)),
            )
            .parent_focus_ring(style.focus_ring());
        let hint = lab.scrub_hover.map(|hovered| {
            let label =
                lab.text(&format!("lab.run.phases.{}", timeline.phase_at(f64::from(hovered) * duration).name.key()));

            Element::container()
                .absolute()
                .inset(None, None, Some(height + DesignTokens::SPACE_1), None)
                .left_percent(hovered)
                .shift_by_own_size(-0.5, 0.0)
                .padding_axes(DesignTokens::SPACE_0_5, DesignTokens::SPACE_2)
                .border_width(1.0, 1.0, 1.0, 1.0)
                .paint(
                    Paint::default()
                        .background(colors.surface_panel)
                        .border(Border::all(1.0, colors.border_subtle))
                        .radius(DesignTokens::RADIUS_SM)
                        .shadows(&style.elevation(2)),
                )
                .pointer_through()
                .access_hidden()
                .child(Element::text(
                    TextBlock::plain(label, style.sans(DesignTokens::TEXT_2XS, 1.5).color(colors.text_primary))
                        .single_line(),
                ))
        });
        let value_text = lab.format(
            "lab.run.position",
            &[
                ("phase", lab.text(&format!("lab.run.phases.{}", run.current_phase().name.key())).into()),
                ("elapsed", format!("{elapsed:.1}").into()),
                ("duration", format!("{duration:.1}").into()),
            ],
        );
        let input = Element::container()
            .key(Self::key())
            .fill_width()
            .height(height)
            .focusable()
            .cursor(if disabled { CursorIcon::Progress } else { CursorIcon::Pointer })
            .role(Role::Slider)
            .label(lab.text("lab.run.scrubber"))
            .value(value_text)
            .numeric(elapsed, 0.0, duration, Self::STEP_SECONDS)
            .on_track(LabMessage::ScrubHover)
            .child(track)
            .children(ticks)
            .child(thumb_element)
            .maybe(hint);

        if disabled {
            return input.disabled(true).opacity(0.5);
        }

        input
            .on_slide(thumb / 2.0, move |share, phase| LabMessage::Scrub {
                seconds: Self::snapped(f64::from(share) * duration, duration),
                phase,
            })
            .on_key(move |press| {
                let page = (duration * Self::PAGE_SHARE).max(Self::STEP_SECONDS);
                let target = match &press.key {
                    Key::Named(NamedKey::ArrowRight) => Self::adjacent_boundary(&timeline, elapsed, true),
                    Key::Named(NamedKey::ArrowLeft) => Self::adjacent_boundary(&timeline, elapsed, false),
                    Key::Named(NamedKey::ArrowUp) => elapsed + Self::STEP_SECONDS,
                    Key::Named(NamedKey::ArrowDown) => elapsed - Self::STEP_SECONDS,
                    Key::Named(NamedKey::PageUp) => elapsed + page,
                    Key::Named(NamedKey::PageDown) => elapsed - page,
                    Key::Named(NamedKey::Home) => 0.0,
                    Key::Named(NamedKey::End) => duration,
                    _ => return None,
                };

                Some(LabMessage::SeekRun(Self::snapped(target, duration)))
            })
    }

    fn snapped(seconds: f64, duration: f64) -> f64 {
        let steps = (seconds.clamp(0.0, duration) / Self::STEP_SECONDS).round();

        (steps * Self::STEP_SECONDS).min(duration)
    }

    fn adjacent_boundary(timeline: &ReactionTimeline, seconds: f64, forward: bool) -> f64 {
        let boundaries: Vec<f64> =
            std::iter::once(0.0).chain(timeline.phases.iter().map(|phase| phase.end_seconds)).collect();

        if forward {
            return boundaries
                .iter()
                .copied()
                .find(|boundary| *boundary > seconds + Self::BOUNDARY_TOLERANCE)
                .unwrap_or(timeline.duration_seconds);
        }

        boundaries.iter().rev().copied().find(|boundary| *boundary < seconds - Self::BOUNDARY_TOLERANCE).unwrap_or(0.0)
    }
}
