use accesskit::{Action, Live, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate};

use crate::element_key::ElementKey;
use crate::frame_node::FrameNode;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;
use crate::live_region::LiveRegion;

pub(crate) struct AccessTreeBuilder;

impl AccessTreeBuilder {
    pub(crate) const WINDOW: NodeId = NodeId(1);

    pub(crate) fn update<Message>(
        nodes: &[LaidOutNode<Message>],
        frames: &[FrameNode],
        focused: Option<ElementKey>,
        scale: f32,
        window_label: &str,
    ) -> TreeUpdate {
        let mut included_parent: Vec<Option<NodeId>> = vec![None; nodes.len()];
        let mut excluded: Vec<bool> = vec![false; nodes.len()];
        let mut children: Vec<(NodeId, Vec<NodeId>)> = vec![(Self::WINDOW, Vec::new())];
        let mut built: Vec<(NodeId, Node)> = Vec::new();

        for (index, node) in nodes.iter().enumerate() {
            let parent_excluded = node.parent.is_some_and(|parent| excluded[parent]);

            excluded[index] = parent_excluded || !frames[index].visible || node.access.hidden;

            let parent_node = node
                .parent
                .and_then(|parent| Self::accessible_id(nodes, &included_parent, parent))
                .unwrap_or(Self::WINDOW);

            included_parent[index] = Some(parent_node);

            if excluded[index] {
                continue;
            }

            let Some(role) = Self::role_of(node) else {
                continue;
            };
            let id = NodeId(node.identity.0);
            let mut access_node = Node::new(role);
            let rect = frames[index].rect.scaled(scale);

            access_node.set_bounds(Rect {
                x0: f64::from(rect.left),
                y0: f64::from(rect.top),
                x1: f64::from(rect.right()),
                y1: f64::from(rect.bottom()),
            });
            Self::describe(&mut access_node, nodes, index);

            match children.iter_mut().find(|(owner, _)| *owner == parent_node) {
                Some((_, list)) => list.push(id),
                None => children.push((parent_node, vec![id])),
            }

            built.push((id, access_node));
        }

        let mut window = Node::new(Role::Window);

        window.set_label(window_label.to_string());

        for (owner, list) in children {
            if owner == Self::WINDOW {
                window.set_children(list);
            } else if let Some((_, node)) = built.iter_mut().find(|(id, _)| *id == owner) {
                node.set_children(list);
            }
        }

        built.insert(0, (Self::WINDOW, window));

        let focus = focused
            .map(|key| NodeId(key.0))
            .filter(|focus| built.iter().any(|(id, _)| id == focus))
            .unwrap_or(Self::WINDOW);

        TreeUpdate { nodes: built, tree: Some(TreeInfo::new(Self::WINDOW)), tree_id: TreeId::ROOT, focus }
    }

    fn accessible_id<Message>(
        nodes: &[LaidOutNode<Message>],
        included_parent: &[Option<NodeId>],
        index: usize,
    ) -> Option<NodeId> {
        if Self::role_of(&nodes[index]).is_some() {
            Some(NodeId(nodes[index].identity.0))
        } else {
            included_parent[index]
        }
    }

    fn role_of<Message>(node: &LaidOutNode<Message>) -> Option<Role> {
        node.access.role.or(match &node.content {
            LaidOutContent::Text { .. } => Some(Role::Label),
            LaidOutContent::Field(_) => Some(Role::TextInput),
            LaidOutContent::Drawing(_) => Some(Role::Image),
            LaidOutContent::Icon(_) | LaidOutContent::Empty if node.behavior.on_click.is_some() => Some(Role::Button),
            LaidOutContent::Icon(_) | LaidOutContent::Empty => None,
        })
    }

    fn describe<Message>(access_node: &mut Node, nodes: &[LaidOutNode<Message>], index: usize) {
        let node = &nodes[index];
        let access = &node.access;

        match (&access.label, &node.content) {
            (Some(label), _) => access_node.set_label(label.clone()),
            (None, LaidOutContent::Text { block, .. }) => {
                access_node.set_value(block.spans.iter().map(|span| span.text.as_str()).collect::<String>());
            }
            (None, _) if node.behavior.on_click.is_some() => {
                let text = Self::descendant_text(nodes, index);

                if !text.is_empty() {
                    access_node.set_label(text);
                }
            }
            _ => {}
        }

        if let LaidOutContent::Field(field) = &node.content {
            access_node.set_value(field.value.clone());
            access_node.set_placeholder(field.placeholder.clone());
        }

        if let Some(description) = &access.description {
            access_node.set_description(description.clone());
        }

        if let Some(value) = &access.value {
            access_node.set_value(value.clone());
        }

        if let Some(numeric) = access.numeric {
            access_node.set_numeric_value(numeric.value);
            access_node.set_min_numeric_value(numeric.minimum);
            access_node.set_max_numeric_value(numeric.maximum);
            access_node.set_numeric_value_step(numeric.step);

            if node.behavior.on_key.is_some() && !node.behavior.disabled {
                access_node.add_action(Action::Increment);
                access_node.add_action(Action::Decrement);
            }
        }

        if let Some(expanded) = access.expanded {
            access_node.set_expanded(expanded);
        }

        if let Some(toggled) = access.toggled {
            access_node.set_toggled(if toggled { Toggled::True } else { Toggled::False });
        }

        if let Some(selected) = access.selected {
            access_node.set_selected(selected);
        }

        if let Some(live) = access.live {
            access_node.set_live(match live {
                LiveRegion::Polite => Live::Polite,
                LiveRegion::Assertive => Live::Assertive,
            });
        }

        if access.modal {
            access_node.set_modal();
        }

        if let Some(descendant) = access.active_descendant {
            access_node.set_active_descendant(NodeId(descendant.0));
        }

        if let Some(controls) = access.controls {
            access_node.set_controls(vec![NodeId(controls.0)]);
        }

        if let Some(shortcut) = &access.keyboard_shortcut {
            access_node.set_keyboard_shortcut(shortcut.clone());
        }

        if node.behavior.disabled {
            access_node.set_disabled();
        }

        if node.behavior.on_click.is_some() && !node.behavior.disabled {
            access_node.add_action(Action::Click);

            if access.expanded.is_some() {
                access_node.add_action(Action::Expand);
                access_node.add_action(Action::Collapse);
            }
        }

        if !node.behavior.disabled
            && (node.behavior.focusable
                || node.behavior.on_click.is_some()
                || matches!(node.content, LaidOutContent::Field(_)))
        {
            access_node.add_action(Action::Focus);
        }

        if matches!(node.content, LaidOutContent::Field(_)) {
            access_node.add_action(Action::SetValue);
        }
    }

    fn descendant_text<Message>(nodes: &[LaidOutNode<Message>], index: usize) -> String {
        let mut words: Vec<String> = Vec::new();

        for (position, node) in nodes.iter().enumerate().skip(index + 1) {
            if !crate::hit_tester::HitTester::within(nodes, position, index) {
                break;
            }

            if let LaidOutContent::Text { block, .. } = &node.content {
                words.push(block.spans.iter().map(|span| span.text.as_str()).collect());
            }
        }

        words.join(" ")
    }
}
