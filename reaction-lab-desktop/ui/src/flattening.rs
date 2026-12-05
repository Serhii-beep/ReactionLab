use std::collections::HashMap;

use taffy::prelude::{NodeId, TaffyTree};

use crate::content::Content;
use crate::element::Element;
use crate::element_key::ElementKey;
use crate::flatten_place::FlattenPlace;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;
use crate::text_alignment::TextAlignment;
use crate::text_layouter::TextLayouter;
use crate::text_node::TextNode;
use crate::ui_rect::UiRect;

pub(crate) struct Flattening<'a, Message> {
    pub(crate) tree: &'a TaffyTree<TextNode>,
    pub(crate) scroll_offsets: &'a HashMap<ElementKey, f32>,
    pub(crate) nodes: &'a mut Vec<LaidOutNode<Message>>,
    pub(crate) layer_count: usize,
}

impl<Message> Flattening<'_, Message> {
    const TEXT_SLACK: f32 = 1.0;

    pub(crate) fn flatten(&mut self, element: Element<Message>, node_id: NodeId, place: FlattenPlace) {
        let FlattenPlace { parent, origin, clip, identity, layer } = place;
        let Ok(layout) = self.tree.layout(node_id) else {
            return;
        };
        let rect = UiRect::new(
            origin.0 + layout.location.x + element.shift_share.0 * layout.size.width,
            origin.1 + layout.location.y + element.shift_share.1 * layout.size.height,
            layout.size.width,
            layout.size.height,
        );
        let content_rect = UiRect::new(
            rect.left + layout.border.left + layout.padding.left,
            rect.top + layout.border.top + layout.padding.top,
            (layout.size.width - layout.border.left - layout.border.right - layout.padding.left - layout.padding.right)
                .max(0.0),
            (layout.size.height
                - layout.border.top
                - layout.border.bottom
                - layout.padding.top
                - layout.padding.bottom)
                .max(0.0),
        );
        let identity = element.key.unwrap_or(identity);
        let layer = if element.layer {
            self.layer_count += 1;
            self.layer_count
        } else {
            layer
        };
        let child_clip = if element.clips {
            clip.intersection(&UiRect::new(
                rect.left + layout.border.left,
                rect.top + layout.border.top,
                (rect.width - layout.border.left - layout.border.right).max(0.0),
                (rect.height - layout.border.top - layout.border.bottom).max(0.0),
            ))
        } else {
            clip
        };
        let scroll_extent = element.behavior.scrolls.then(|| {
            let padding_box_height = rect.height - layout.border.top - layout.border.bottom;

            (layout.scrollable_overflow_rect.bottom - padding_box_height).max(0.0)
        });
        let scroll_offset = scroll_extent
            .map_or(0.0, |extent| self.scroll_offsets.get(&identity).copied().unwrap_or(0.0).clamp(0.0, extent));
        let Element {
            paint,
            hover_paint,
            pressed_paint,
            focus_paint,
            color,
            hover_color,
            content,
            children,
            behavior,
            access,
            transition,
            enter,
            hidden,
            focus_from_parent,
            scroll_gutter,
            ..
        } = element;
        let content = match content {
            Content::Empty => LaidOutContent::Empty,
            Content::Icon(mark) => LaidOutContent::Icon(mark),
            Content::Field(field) => LaidOutContent::Field(field),
            Content::Drawing(drawing) => LaidOutContent::Drawing(drawing),
            Content::Text(block) => {
                let hash = TextLayouter::hash_of(&block);
                let width = (block.wraps || block.ellipsis || block.alignment != TextAlignment::Start)
                    .then_some(content_rect.width + Self::TEXT_SLACK);

                LaidOutContent::Text { block, hash, width }
            }
        };
        let index = self.nodes.len();

        self.nodes.push(LaidOutNode {
            identity,
            parent,
            rect,
            content_rect,
            clip,
            layer,
            paint,
            hover_paint,
            pressed_paint,
            focus_paint,
            color,
            hover_color,
            content,
            behavior,
            access,
            transition,
            enter,
            hidden,
            scroll_extent,
            focus_from_parent,
            scroll_gutter,
        });

        let child_ids = self.tree.children(node_id).unwrap_or_default();

        for (position, (child, child_id)) in children.into_iter().zip(child_ids).enumerate() {
            let place = FlattenPlace {
                parent: Some(index),
                origin: (rect.left, rect.top - scroll_offset),
                clip: child_clip,
                identity: identity.indexed(position),
                layer,
            };

            self.flatten(child, child_id, place);
        }
    }
}
