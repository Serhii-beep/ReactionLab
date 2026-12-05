use crate::frame_node::FrameNode;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;

pub(crate) struct HitTester;

impl HitTester {
    pub(crate) fn target<Message>(
        nodes: &[LaidOutNode<Message>],
        frames: &[FrameNode],
        point: (f32, f32),
    ) -> Option<usize> {
        let floor = Self::modal_floor(nodes, frames);

        (floor..nodes.len()).rev().find(|&index| {
            let frame = &frames[index];

            frame.visible
                && Self::captures(&nodes[index])
                && frame.clip.contains(point.0, point.1)
                && frame.rect.contains(point.0, point.1)
                && !Self::passes_through(nodes, index)
        })
    }

    pub(crate) fn modal_floor<Message>(nodes: &[LaidOutNode<Message>], frames: &[FrameNode]) -> usize {
        nodes
            .iter()
            .enumerate()
            .rev()
            .find(|(index, node)| node.behavior.modal && frames[*index].visible)
            .map_or(0, |(index, _)| index)
    }

    pub(crate) fn chain<Message>(nodes: &[LaidOutNode<Message>], index: usize) -> Vec<usize> {
        let mut chain = vec![index];
        let mut current = nodes[index].parent;

        while let Some(parent) = current {
            chain.push(parent);
            current = nodes[parent].parent;
        }

        chain
    }

    pub(crate) fn within<Message>(nodes: &[LaidOutNode<Message>], index: usize, ancestor: usize) -> bool {
        let mut current = Some(index);

        while let Some(node) = current {
            if node == ancestor {
                return true;
            }

            current = nodes[node].parent;
        }

        false
    }

    fn captures<Message>(node: &LaidOutNode<Message>) -> bool {
        node.paint.background.is_some()
            || node.paint.border.is_some()
            || node.paint.glass
            || node.behavior.interactive()
            || node.behavior.scrolls
            || node.behavior.modal
            || !matches!(node.content, LaidOutContent::Empty)
    }

    fn passes_through<Message>(nodes: &[LaidOutNode<Message>], index: usize) -> bool {
        Self::chain(nodes, index).into_iter().any(|node| nodes[node].behavior.pointer_through)
    }
}
