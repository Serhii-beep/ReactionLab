use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::{Border, DesignTokens, Element, ElementKey, Paint, Rgba, TextBlock};
use winit::keyboard::{Key, NamedKey};
use winit::window::CursorIcon;

use crate::control_size::ControlSize;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::run_step::RunStep;
use crate::shell_style::ShellStyle;

pub(crate) struct RunStepsView;

impl RunStepsView {
    pub(crate) fn option_key(step: RunStep) -> ElementKey {
        ElementKey::named("run-steps").child(step.key())
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let current = lab.run.step;
        let index = RunStep::ALL.iter().position(|step| *step == current).unwrap_or(0);
        let last = RunStep::ALL.len() - 1;
        let options = RunStep::ALL.into_iter().map(|step| {
            let checked = step == current;
            let label = lab.text(&format!("lab.run.steps.{}", step.key()));
            let paint = if checked {
                Paint::default()
                    .background(colors.surface_raised)
                    .radius(DesignTokens::RADIUS_SM)
                    .border(Border::all(1.0, colors.border_default))
            } else {
                Paint::default().background(Rgba::TRANSPARENT).radius(DesignTokens::RADIUS_SM)
            };

            Element::container()
                .key(Self::option_key(step))
                .row()
                .center_items()
                .height(style.control_height(ControlSize::Small))
                .padding_axes(0.0, DesignTokens::SPACE_3)
                .paint(paint)
                .focus_ring(style.focus_ring())
                .color(if checked { colors.text_primary } else { colors.text_secondary })
                .hover_color(colors.text_primary)
                .transition(style.quick())
                .on_click(LabMessage::StepRun(step))
                .on_key(move |press| {
                    let next = match &press.key {
                        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
                            if index == last {
                                0
                            } else {
                                index + 1
                            }
                        }
                        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
                            if index == 0 {
                                last
                            } else {
                                index - 1
                            }
                        }
                        Key::Named(NamedKey::Home) => 0,
                        Key::Named(NamedKey::End) => last,
                        _ => return None,
                    };

                    Some(LabMessage::StepRun(RunStep::ALL[next]))
                })
                .focusable()
                .cursor(CursorIcon::Pointer)
                .role(Role::RadioButton)
                .toggled(checked)
                .label(label.clone())
                .child(Element::text(
                    TextBlock::plain(label, style.sans(DesignTokens::TEXT_XS, 1.25).weight(500)).single_line(),
                ))
        });

        Element::container().row().child(
            Element::container()
                .row()
                .gap(DesignTokens::SPACE_0_5)
                .padding(DesignTokens::SPACE_0_5)
                .background(colors.surface_active)
                .radius(DesignTokens::RADIUS_MD)
                .role(Role::RadioGroup)
                .label(lab.text("lab.run.stepsLabel"))
                .children(options),
        )
    }
}
