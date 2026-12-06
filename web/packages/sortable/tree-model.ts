import { flattenTree } from '../utils/tree';

/** A node of a SortableTree's value: an id, and the nodes under it. */
export interface SortableNode {
    id: string;
    children?: SortableNode[];
}

/** Somewhere a node can go: under `parentId` (null: the top), at `index` among its children. */
export interface TreePlace {
    parentId: string | null;
    index: number;
}

/** A place, as where it is among the rows: before row `gap` (after the last, at the end), `depth` deep. */
export interface TreeSlot extends TreePlace {
    gap: number;
    depth: number;
}

/** Every node's row (all open), by id: its depth, parent and place among its siblings. */
export function indexTree(nodes: readonly SortableNode[]) {
    return new Map(flattenTree(nodes).map((row) => [row.key, row]));
}

/** The tree without `id` (and what's under it), and that node. */
export function removeNode(nodes: readonly SortableNode[], id: string): [SortableNode[], SortableNode | null] {
    let found: SortableNode | null = null;
    const without = (list: readonly SortableNode[]): SortableNode[] =>
        list.flatMap((node) => {
            if (node.id === id) {
                found = node;
                return [];
            }
            return node.children ? [{ ...node, children: without(node.children) }] : [node];
        });
    const rest = without(nodes);
    return [rest, found];
}

/** The tree with `node` put at `place`. */
export function insertNode(nodes: readonly SortableNode[], place: TreePlace, node: SortableNode): SortableNode[] {
    if (place.parentId === null) return [...nodes.slice(0, place.index), node, ...nodes.slice(place.index)];
    return nodes.map((n) => {
        if (n.id === place.parentId) {
            const kids = n.children ?? [];
            return { ...n, children: [...kids.slice(0, place.index), node, ...kids.slice(place.index)] };
        }
        return n.children ? { ...n, children: insertNode(n.children, place, node) } : n;
    });
}

/**
 * Everywhere a node can go, given the tree without it and the rows still
 * shown. Between two rows it can be as deep as under the one above, or as
 * shallow as the one below: it joins the group of whichever level it's at.
 * `allowed` says which parents take it.
 */
export function treeSlots(
    tree: readonly SortableNode[],
    rows: readonly { key: string }[],
    allowed: (parentId: string | null) => boolean,
): TreeSlot[] {
    const info = indexTree(tree);
    const ancestorAt = (id: string, depth: number) => {
        let row = info.get(id)!;
        while (row.depth > depth) row = info.get(row.parentKey!)!;
        return row;
    };
    const slots: TreeSlot[] = [];
    for (let gap = 0; gap <= rows.length; gap++) {
        const prev = gap > 0 ? info.get(rows[gap - 1].key) : undefined;
        const next = gap < rows.length ? info.get(rows[gap].key) : undefined;
        const deepest = prev ? prev.depth + 1 : 0;
        const shallowest = next ? next.depth : 0;
        for (let depth = shallowest; depth <= deepest; depth++) {
            const place: TreePlace = !prev
                ? { parentId: null, index: 0 }
                : depth === prev.depth + 1
                  ? { parentId: prev.key, index: 0 }
                  : (() => {
                        const sibling = ancestorAt(prev.key, depth);
                        return { parentId: sibling.parentKey, index: sibling.position };
                    })();
            if (allowed(place.parentId)) slots.push({ ...place, gap, depth });
        }
    }
    return slots;
}

/** Of the slots at `gap`, the one nearest `depth`, the shallower on a tie. */
export function nearestSlot(slots: readonly TreeSlot[], gap: number, depth: number): TreeSlot | null {
    let best: TreeSlot | null = null;
    for (const slot of slots) {
        if (slot.gap !== gap) continue;
        if (!best || Math.abs(slot.depth - depth) < Math.abs(best.depth - depth)) best = slot;
    }
    return best;
}
