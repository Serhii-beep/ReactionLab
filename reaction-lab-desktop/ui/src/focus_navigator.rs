use crate::element_key::ElementKey;
use crate::frame_node::FrameNode;
use crate::hit_tester::HitTester;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;

pub(crate) struct FocusNavigator;

impl FocusNavigator {
    pub(crate) fn focusable<Message>(node: &LaidOutNode<Message>) -> bool {
        !node.behavior.disabled
            && (node.behavior.focusable
                || node.behavior.on_click.is_some()
                || matches!(node.content, LaidOutContent::Field(_)))
    }

    pub(crate) fn next<Message>(
        nodes: &[LaidOutNode<Message>],
        frames: &[FrameNode],
        current: Option<ElementKey>,
        backward: bool,
    ) -> Option<ElementKey> {
        let floor = HitTester::modal_floor(nodes, frames);
        let candidates: Vec<ElementKey> = (floor..nodes.len())
            .filter(|&index| frames[index].visible && Self::focusable(&nodes[index]) && !nodes[index].access.hidden)
            .map(|index| nodes[index].identity)
            .collect();
        let position = current.and_then(|current| candidates.iter().position(|candidate| *candidate == current));
        let count = candidates.len();

        if count == 0 {
            return None;
        }

        let next = match (position, backward) {
            (Some(position), false) => (position + 1) % count,
            (Some(position), true) => (position + count - 1) % count,
            (None, false) => 0,
            (None, true) => count - 1,
        };

        Some(candidates[next])
    }

    pub(crate) fn focus_target<Message>(nodes: &[LaidOutNode<Message>], index: usize) -> Option<ElementKey> {
        HitTester::chain(nodes, index)
            .into_iter()
            .find(|&node| Self::focusable(&nodes[node]))
            .map(|node| nodes[node].identity)
    }
}
