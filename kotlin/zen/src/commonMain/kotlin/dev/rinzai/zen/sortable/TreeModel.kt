package dev.rinzai.zen.sortable

import androidx.compose.runtime.Immutable
import dev.rinzai.zen.tree.TreeRowData
import dev.rinzai.zen.tree.flattenTree
import kotlin.math.abs

/** A node of a SortableTree's value: an id, and the nodes under it. */
@Immutable
data class SortableNode(val id: String, val children: List<SortableNode>? = null)

/** Somewhere a node can go: under `parentId` (null: the top), at `index` among its children. */
internal data class TreePlace(val parentId: String?, val index: Int)

/** A place, as where it is among the rows: before row `gap` (after the last, at the end), `depth` deep. */
internal data class TreeSlot(val place: TreePlace, val gap: Int, val depth: Int) {
    val parentId get() = place.parentId
}

/** A SortableTree's rows to show, in order, as Tree's flattenTree gives them: a node's children follow it while `isExpanded(id)` says it's open. */
fun flattenTree(nodes: List<SortableNode>, isExpanded: (String) -> Boolean = { true }): List<TreeRowData<SortableNode>> =
    flattenTree(nodes, { it.id }, { it.children }, isExpanded)

/** Every node's row (all open), by id: its depth, parent and place among its siblings. */
internal fun indexTree(nodes: List<SortableNode>): Map<String, TreeRowData<SortableNode>> = flattenTree(nodes).associateBy { it.key }

/** The tree without `id` (and what's under it), and that node. */
internal fun removeNode(nodes: List<SortableNode>, id: String): Pair<List<SortableNode>, SortableNode?> {
    var found: SortableNode? = null
    fun without(list: List<SortableNode>): List<SortableNode> = list.flatMap { node ->
        when {
            node.id == id -> { found = node; emptyList() }
            node.children != null -> listOf(node.copy(children = without(node.children)))
            else -> listOf(node)
        }
    }
    val rest = without(nodes)
    return rest to found
}

/** The tree with `node` put at `place`. */
internal fun insertNode(nodes: List<SortableNode>, place: TreePlace, node: SortableNode): List<SortableNode> {
    fun List<SortableNode>.with(index: Int) = toMutableList().apply { add(index, node) }
    if (place.parentId == null) return nodes.with(place.index)
    return nodes.map { n ->
        when {
            n.id == place.parentId -> n.copy(children = (n.children ?: emptyList()).with(place.index))
            n.children != null -> n.copy(children = insertNode(n.children, place, node))
            else -> n
        }
    }
}


/**
 * Everywhere a node can go, given the tree without it and the rows still shown. Between two rows
 * it can be as deep as under the one above, or as shallow as the one below: it joins the group of
 * whichever level it's at. `allowed` says which parents take it.
 */
internal fun treeSlots(tree: List<SortableNode>, rows: List<String>, allowed: (String?) -> Boolean): List<TreeSlot> {
    val info = indexTree(tree)
    fun ancestorAt(id: String, depth: Int): TreeRowData<SortableNode> {
        var row = info.getValue(id)
        while (row.depth > depth) row = info.getValue(row.parentKey!!)
        return row
    }
    val slots = mutableListOf<TreeSlot>()
    for (gap in 0..rows.size) {
        val prev = if (gap > 0) info[rows[gap - 1]] else null
        val next = if (gap < rows.size) info[rows[gap]] else null
        val deepest = if (prev != null) prev.depth + 1 else 0
        val shallowest = next?.depth ?: 0
        for (depth in shallowest..deepest) {
            val place = when {
                prev == null -> TreePlace(null, 0)
                depth == prev.depth + 1 -> TreePlace(prev.key, 0)
                else -> ancestorAt(prev.key, depth).let { TreePlace(it.parentKey, it.position) }
            }
            if (allowed(place.parentId)) slots += TreeSlot(place, gap, depth)
        }
    }
    return slots
}

/** Of the slots at `gap`, the one nearest `depth`, the shallower on a tie. */
internal fun nearestSlot(slots: List<TreeSlot>, gap: Int, depth: Int): TreeSlot? {
    var best: TreeSlot? = null
    for (slot in slots) {
        if (slot.gap != gap) continue
        if (best == null || abs(slot.depth - depth) < abs(best.depth - depth)) best = slot
    }
    return best
}
