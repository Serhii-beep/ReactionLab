use std::collections::{HashMap, HashSet};
use std::time::Instant;

use crate::element_key::ElementKey;
use crate::frame_node::FrameNode;
use crate::interaction_state::InteractionState;
use crate::laid_out_node::LaidOutNode;
use crate::paint::Paint;
use crate::paint_animation::PaintAnimation;
use crate::paint_target::PaintTarget;
use crate::rgba::Rgba;
use crate::transition::Transition;
use crate::ui_rect::UiRect;

pub(crate) struct FrameResolver<'a> {
    pub(crate) interaction: &'a InteractionState,
    pub(crate) animations: &'a mut HashMap<ElementKey, PaintAnimation>,
    pub(crate) seen: &'a HashSet<ElementKey>,
    pub(crate) reduced_motion: bool,
    pub(crate) now: Instant,
}

impl FrameResolver<'_> {
    pub(crate) fn resolve<Message>(&mut self, nodes: &[LaidOutNode<Message>]) -> Vec<FrameNode> {
        let mut frames: Vec<FrameNode> = Vec::with_capacity(nodes.len());

        for node in nodes {
            let (parent_scale, parent_translate, parent_opacity, parent_color, parent_visible) =
                node.parent.map_or((1.0, (0.0, 0.0), 1.0, Rgba::BLACK, true), |parent| {
                    let parent = &frames[parent];

                    (parent.scale, parent.translate, parent.opacity, parent.color, parent.visible)
                });
            let hovered = self.interaction.hovered.contains(&node.identity);
            let pressed = self.interaction.pressed == Some(node.identity);
            let focused = self.interaction.focused == Some(node.identity);
            let ringed = focused
                || (node.focus_from_parent
                    && node.parent.is_some_and(|parent| self.interaction.focused == Some(nodes[parent].identity)));
            let paint = self.paint_of(node, hovered, pressed, ringed);
            let own_color = if hovered { node.hover_color.or(node.color) } else { node.color };
            let target = PaintTarget::of(&paint, own_color.unwrap_or(parent_color));
            let shown = self.animated(node.identity, node.transition, node.enter.as_ref(), target);
            let center = (node.rect.center_left(), node.rect.center_top());
            let own_translate =
                (center.0 * (1.0 - shown.scale) + shown.offset_left, center.1 * (1.0 - shown.scale) + shown.offset_top);
            let scale = shown.scale * parent_scale;
            let translate = (
                own_translate.0 * parent_scale + parent_translate.0,
                own_translate.1 * parent_scale + parent_translate.1,
            );
            let transformed = |rect: UiRect| {
                UiRect::new(
                    rect.left * scale + translate.0,
                    rect.top * scale + translate.1,
                    rect.width * scale,
                    rect.height * scale,
                )
            };
            let clip = UiRect::new(
                node.clip.left * parent_scale + parent_translate.0,
                node.clip.top * parent_scale + parent_translate.1,
                node.clip.width * parent_scale,
                node.clip.height * parent_scale,
            );
            let opacity = parent_opacity * shown.opacity;
            let mut shown_paint = paint;

            if shown_paint.background.is_some() || shown.background.alpha > 0.0 {
                shown_paint.background = Some(shown.background);
            }

            if let Some(border) = &mut shown_paint.border {
                border.color = shown.border_color;
            }

            frames.push(FrameNode {
                rect: transformed(node.rect),
                content_rect: transformed(node.content_rect),
                clip,
                scale,
                translate,
                opacity,
                paint: shown_paint,
                color: shown.color,
                visible: parent_visible && !node.hidden && opacity > 0.0,
                focused,
            });
        }

        frames
    }

    fn paint_of<Message>(&self, node: &LaidOutNode<Message>, hovered: bool, pressed: bool, focused: bool) -> Paint {
        let state_paint = if pressed && !node.behavior.disabled {
            node.pressed_paint.as_ref().or(node.hover_paint.as_ref())
        } else if hovered && !node.behavior.disabled {
            node.hover_paint.as_ref()
        } else {
            None
        };
        let mut paint = state_paint.cloned().unwrap_or_else(|| node.paint.clone());

        if focused
            && self.interaction.focus_visible
            && let Some(focus) = &node.focus_paint
        {
            paint.shadows.extend_from_slice(&focus.shadows);

            if let Some(border) = focus.border {
                paint.border = Some(border);
            }

            if let Some(background) = focus.background {
                paint.background = Some(background);
            }
        }

        paint
    }

    fn animated(
        &mut self,
        identity: ElementKey,
        transition: Option<Transition>,
        enter: Option<&(Paint, Transition)>,
        target: PaintTarget,
    ) -> PaintTarget {
        let shortened = |transition: Transition| {
            if self.reduced_motion {
                Transition::new(0.0, transition.easing).delayed(transition.delay_seconds)
            } else {
                transition
            }
        };
        let now = self.now;

        if let Some(animation) = self.animations.get_mut(&identity) {
            if animation.to != target {
                let current = animation.value_at(now);
                let transition = transition.map_or(Transition::new(0.0, Transition::STANDARD), shortened);

                *animation = PaintAnimation { from: current, to: target, started: now, transition };
            }

            return animation.value_at(now);
        }

        let entering = enter.filter(|_| !self.seen.contains(&identity));

        if transition.is_none() && entering.is_none() {
            return target;
        }

        let animation = match entering {
            Some((from_paint, enter_transition)) => PaintAnimation {
                from: PaintTarget {
                    opacity: from_paint.opacity,
                    offset_left: from_paint.offset_left,
                    offset_top: from_paint.offset_top,
                    scale: from_paint.scale,
                    ..target
                },
                to: target,
                started: now,
                transition: shortened(*enter_transition),
            },
            None => PaintAnimation {
                from: target,
                to: target,
                started: now,
                transition: Transition::new(0.0, Transition::STANDARD),
            },
        };
        let shown = animation.value_at(now);

        self.animations.insert(identity, animation);

        shown
    }
}
