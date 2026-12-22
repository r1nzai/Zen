//! Where things can go in a tree.

use std::collections::HashMap;

use gpui::SharedString;

use crate::flatten_tree;

/// A node of a sortable tree: an id, and the nodes under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SortableNode {
    pub id: SharedString,
    pub children: Vec<SortableNode>,
}

impl SortableNode {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
    }

    pub fn children(mut self, children: impl IntoIterator<Item = SortableNode>) -> Self {
        self.children.extend(children);
        self
    }
}

/// Somewhere a node can go: under `parent` (`None`: the top), at `index` among its children.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Place {
    pub parent: Option<SharedString>,
    pub index: usize,
}

/// A place as where it is among the rows: before row `gap`, `depth` deep.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Slot {
    pub place: Place,
    pub gap: usize,
    pub depth: usize,
}

#[derive(Clone, Debug)]
pub(super) struct NodeInfo {
    pub parent: Option<SharedString>,
    pub depth: usize,
    /// From 1.
    pub position: usize,
    pub siblings: usize,
}

/// Every node by id: its depth, parent and place among its siblings.
pub(super) fn index_tree(nodes: &[SortableNode]) -> HashMap<SharedString, NodeInfo> {
    let rows = flatten_tree(nodes, &|n| n.id.clone(), &|n| &n.children, &|_| true);
    rows.into_iter()
        .map(|row| {
            let info = NodeInfo {
                parent: row.parent,
                depth: row.depth,
                position: row.position,
                siblings: row.siblings,
            };
            (row.key, info)
        })
        .collect()
}

/// Takes `id`, and what's under it, out of the tree.
pub(super) fn remove_node(nodes: &mut Vec<SortableNode>, id: &str) -> Option<SortableNode> {
    if let Some(at) = nodes.iter().position(|node| node.id == id) {
        return Some(nodes.remove(at));
    }
    nodes
        .iter_mut()
        .find_map(|node| remove_node(&mut node.children, id))
}

/// Puts `node` at `place`.
pub(super) fn insert_node(nodes: &mut Vec<SortableNode>, place: &Place, node: SortableNode) {
    fn find<'a>(nodes: &'a mut Vec<SortableNode>, id: &str) -> Option<&'a mut Vec<SortableNode>> {
        for node in nodes {
            if node.id == id {
                return Some(&mut node.children);
            }
            if let Some(found) = find(&mut node.children, id) {
                return Some(found);
            }
        }
        None
    }
    let list = match &place.parent {
        None => Some(nodes),
        Some(parent) => find(nodes, parent),
    };
    if let Some(list) = list {
        list.insert(place.index.min(list.len()), node);
    }
}

/// Everywhere a node can go, given the tree without it and the rows still shown. Between two rows
/// it can be as deep as under the one above, or as shallow as the one below: it joins the group of
/// whichever level it's at. `allowed` says which parents take it.
pub(super) fn tree_slots(
    tree: &[SortableNode],
    rows: &[SharedString],
    allowed: impl Fn(Option<&str>) -> bool,
) -> Vec<Slot> {
    let info = index_tree(tree);
    let mut slots = Vec::new();
    for gap in 0..=rows.len() {
        let above = gap
            .checked_sub(1)
            .and_then(|i| Some((&rows[i], info.get(&rows[i])?)));
        let below = rows.get(gap).and_then(|id| info.get(id));
        let deepest = above.map_or(0, |(_, row)| row.depth + 1);
        let shallowest = below.map_or(0, |row| row.depth);
        for depth in shallowest..=deepest {
            let place = match above {
                None => Place {
                    parent: None,
                    index: 0,
                },
                Some((id, row)) if depth == row.depth + 1 => Place {
                    parent: Some(id.clone()),
                    index: 0,
                },
                Some((_, row)) => {
                    // After the one over it at this level.
                    let mut over = row;
                    while over.depth > depth {
                        let Some(parent) = over.parent.as_ref().and_then(|id| info.get(id)) else {
                            break;
                        };
                        over = parent;
                    }
                    Place {
                        parent: over.parent.clone(),
                        index: over.position,
                    }
                }
            };
            if allowed(place.parent.as_deref()) {
                slots.push(Slot { place, gap, depth });
            }
        }
    }
    slots
}

/// Of the slots at `gap`, the one nearest `depth`, the shallower on a tie.
pub(super) fn nearest_slot(slots: &[Slot], gap: usize, depth: isize) -> Option<&Slot> {
    let far = |slot: &&Slot| (slot.depth as isize - depth).unsigned_abs();
    let mut best: Option<&Slot> = None;
    for slot in slots.iter().filter(|slot| slot.gap == gap) {
        if best.is_none_or(|b| far(&slot) < far(&b)) {
            best = Some(slot);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(id: &'static str) -> SortableNode {
        SortableNode::new(id)
    }

    /// home (rent, power), food (dining (coffee))
    fn plan() -> Vec<SortableNode> {
        vec![
            n("home").children([n("rent"), n("power")]),
            n("food").children([n("dining").children([n("coffee")])]),
        ]
    }

    fn at(parent: Option<&'static str>, index: usize) -> Place {
        Place {
            parent: parent.map(Into::into),
            index,
        }
    }

    #[test]
    fn a_node_moves_with_what_is_under_it() {
        let mut tree = plan();
        let node = remove_node(&mut tree, "dining").unwrap();
        assert_eq!(node.children, [n("coffee")]);
        insert_node(&mut tree, &at(Some("home"), 1), node);
        let ids: Vec<_> = tree[0].children.iter().map(|c| c.id.to_string()).collect();
        assert_eq!(ids, ["rent", "dining", "power"]);
        assert!(tree[1].children.is_empty());
    }

    #[test]
    fn between_two_rows_it_can_join_any_level_from_one_to_the_other() {
        let mut tree = plan();
        remove_node(&mut tree, "rent");
        let rows = ["home", "power", "food", "dining", "coffee"].map(SharedString::from);
        let slots = tree_slots(&tree, &rows, |_| true);
        let places = |gap: usize| -> Vec<_> {
            let here = slots.iter().filter(|slot| slot.gap == gap);
            here.map(|slot| (slot.depth, slot.place.clone())).collect()
        };
        assert_eq!(places(0), [(0, at(None, 0))]);
        // After power: before food, in home, or under power.
        assert_eq!(
            places(2),
            [
                (0, at(None, 1)),
                (1, at(Some("home"), 1)),
                (2, at(Some("power"), 0))
            ]
        );
        // At the end: any level out from under coffee.
        assert_eq!(places(5).len(), 4);
        assert_eq!(nearest_slot(&slots, 5, 9).unwrap().depth, 3);
        assert_eq!(nearest_slot(&slots, 5, -2).unwrap().depth, 0);
        assert!(
            tree_slots(&tree, &rows, |parent| parent.is_none())
                .iter()
                .all(|slot| slot.depth == 0)
        );
    }
}
