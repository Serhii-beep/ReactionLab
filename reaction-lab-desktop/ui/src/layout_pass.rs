use std::collections::{HashMap, HashSet};

use taffy::prelude::{AvailableSpace, NodeId, Size, Style, TaffyTree};
use taffy::util::ResolveOrZero;
use taffy::{LayoutInput, LayoutOutput, TaffyResult, compute_leaf_layout};

use crate::content::Content;
use crate::element::Element;
use crate::element_key::ElementKey;
use crate::flatten_place::FlattenPlace;
use crate::flattening::Flattening;
use crate::font_library::FontLibrary;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;
use crate::text_block::TextBlock;
use crate::text_cache::TextCache;
use crate::text_layouter::TextLayouter;
use crate::text_node::TextNode;
use crate::ui_rect::UiRect;

pub(crate) struct LayoutPass<'a> {
    pub(crate) fonts: &'a mut FontLibrary,
    pub(crate) text: &'a mut TextCache,
    pub(crate) scroll_offsets: &'a HashMap<ElementKey, f32>,
    pub(crate) overflowing: &'a HashSet<ElementKey>,
}

impl LayoutPass<'_> {
    pub(crate) fn run<Message>(self, root: Element<Message>, width: f32, height: f32) -> Vec<LaidOutNode<Message>> {
        let mut tree: TaffyTree<TextNode> = TaffyTree::new();
        let mut blocks: Vec<(TextBlock, u64)> = Vec::new();
        let mut field_heights: Vec<f32> = Vec::new();
        let Ok(root_id) = Self::build(&mut tree, &root, &mut blocks, &mut field_heights, self.overflowing) else {
            return Vec::new();
        };
        let LayoutPass { fonts, text, scroll_offsets, .. } = self;

        text.begin_generation();

        let measured = tree.compute_layout_with_measure(
            root_id,
            Size { width: AvailableSpace::Definite(width), height: AvailableSpace::Definite(height) },
            |inputs: LayoutInput, _node: NodeId, context: Option<&mut TextNode>, style: &Style| -> LayoutOutput {
                match context {
                    None => compute_leaf_layout(inputs, style, |_, _| 0.0, |_, _| Size::ZERO),
                    Some(TextNode::Field(index)) => {
                        let line_height = field_heights[*index];

                        compute_leaf_layout(
                            inputs,
                            style,
                            |_, _| 0.0,
                            |known, _| Size {
                                width: known.width.unwrap_or(0.0),
                                height: known.height.unwrap_or(line_height),
                            },
                        )
                    }
                    Some(TextNode::Block(index)) => {
                        let (block, hash) = &blocks[*index];
                        let mut baseline = None;
                        let mut output = compute_leaf_layout(
                            inputs,
                            style,
                            |_, _| 0.0,
                            |known, available| {
                                let width = known.width.or(match available.width {
                                    AvailableSpace::Definite(width) => Some(width),
                                    AvailableSpace::MinContent => Some(0.0),
                                    AvailableSpace::MaxContent => None,
                                });
                                let width = if block.wraps || block.ellipsis { width } else { None };
                                let (measured_width, measured_height, first_baseline) =
                                    text.measure(fonts, block, *hash, width);

                                baseline = first_baseline;

                                Size {
                                    width: known.width.unwrap_or((measured_width * 64.0).ceil() / 64.0),
                                    height: known.height.unwrap_or(measured_height),
                                }
                            },
                        );

                        if let Some(baseline) = baseline {
                            let parent_width = inputs.parent_size.width;
                            let content_top = style.padding.top.resolve_or_zero(parent_width, |_, _| 0.0)
                                + style.border.top.resolve_or_zero(parent_width, |_, _| 0.0);

                            output.baselines.first = Some(content_top + baseline);
                        }

                        output
                    }
                }
            },
        );

        let mut nodes = Vec::new();

        if measured.is_ok() {
            let mut flattening = Flattening { tree: &tree, scroll_offsets, nodes: &mut nodes, layer_count: 0 };
            let place = FlattenPlace {
                parent: None,
                origin: (0.0, 0.0),
                clip: UiRect::new(0.0, 0.0, width, height),
                identity: ElementKey::named("root"),
                layer: 0,
            };

            flattening.flatten(root, root_id, place);
        }

        for node in &nodes {
            if let LaidOutContent::Text { ref block, hash, width } = node.content {
                text.buffer(fonts, block, hash, width);
            }
        }

        nodes
    }

    fn build<Message>(
        tree: &mut TaffyTree<TextNode>,
        element: &Element<Message>,
        blocks: &mut Vec<(TextBlock, u64)>,
        field_heights: &mut Vec<f32>,
        overflowing: &HashSet<ElementKey>,
    ) -> TaffyResult<NodeId> {
        let mut style = element.style.clone();

        if element.scroll_gutter > 0.0 && element.key.is_some_and(|key| overflowing.contains(&key)) {
            let right = style.padding.right.into_raw().value();

            style.padding.right = taffy::LengthPercentage::length(right + element.scroll_gutter);
        }

        match &element.content {
            Content::Text(block) => {
                blocks.push((block.clone(), TextLayouter::hash_of(block)));
                tree.new_leaf_with_context(style, TextNode::Block(blocks.len() - 1))
            }
            Content::Field(field) => {
                field_heights.push(field.style.line_height);
                tree.new_leaf_with_context(style, TextNode::Field(field_heights.len() - 1))
            }
            Content::Empty | Content::Icon(_) | Content::Drawing(_) => {
                let children = element
                    .children
                    .iter()
                    .map(|child| Self::build(tree, child, blocks, field_heights, overflowing))
                    .collect::<TaffyResult<Vec<NodeId>>>()?;

                tree.new_with_children(style, &children)
            }
        }
    }
}
