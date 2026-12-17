package dev.rinzai.zen

import androidx.compose.foundation.ScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.table.TableScrollState
import kotlin.math.ceil
import kotlin.math.floor

/** One item a virtual list has now: its place, and where it starts from the start of the list. */
@Immutable
data class VirtualItem(val index: Int, val start: Dp, val size: Dp)

/** The items in view (and a few either side), and the room the others take above and below. */
@Immutable
class VirtualList internal constructor(val items: List<VirtualItem>, val totalSize: Dp, val paddingTop: Dp, val paddingBottom: Dp)

/** The columns in view (and a few either side), and the room the others take before and after. */
@Immutable
class VirtualColumns internal constructor(val items: List<VirtualItem>, val totalSize: Dp, val paddingStart: Dp, val paddingEnd: Dp)

/**
 * Windowing for a scrolling list whose rows are all `itemHeight` tall: only the rows in view of
 * `scroll` (plus `overscan` either side) are had, so a list of thousands costs as much as one of a
 * screenful. `keep` is a row to have even out of view (one being dragged), and those between it and
 * the rest. `offset` is what scrolls above the first row (a page's header, when the list sits in
 * `Zen.page.scroll`). It changes only as rows come into or go out of view, not with every pixel
 * scrolled. Key each row by its index, `for (item in rows.items) key(item.index) { … }`, so a
 * shifting window moves rows instead of rebuilding them all.
 */
@Composable
fun rememberVirtualList(count: Int, itemHeight: Dp, scroll: ScrollState, offset: Dp = 0.dp, overscan: Int = 6, keep: Int? = null): VirtualList =
    window(count, itemHeight, scroll, { scroll.value }, { scroll.viewportSize }, offset, overscan, keep).let { VirtualList(it.items, it.total, it.before, it.after) }

/** For a TableContainer's rows: give the container the same `scroll`. */
@Composable
fun rememberVirtualList(count: Int, itemHeight: Dp, scroll: TableScrollState, overscan: Int = 6, keep: Int? = null): VirtualList =
    window(count, itemHeight, scroll, { scroll.value }, { scroll.viewportSize }, 0.dp, overscan, keep).let { VirtualList(it.items, it.total, it.before, it.after) }

/**
 * Windowing for columns that are all `itemWidth` wide, scrolling sideways by `scroll` (a
 * TableContainer's `horizontalScroll`): only the columns in view (plus `overscan` either side) are
 * had. In a table, put a TableSpacerCell `paddingStart` wide before them in every row and one
 * `paddingEnd` wide after. `offset` is what comes before the first column (a sticky first column's
 * width); `keep` is a column to have even out of view (one with a cell being edited), and those
 * between it and the rest.
 */
@Composable
fun rememberVirtualColumns(count: Int, itemWidth: Dp, scroll: ScrollState, offset: Dp = 0.dp, overscan: Int = 2, keep: Int? = null): VirtualColumns =
    window(count, itemWidth, scroll, { scroll.value }, { scroll.viewportSize }, offset, overscan, keep).let { VirtualColumns(it.items, it.total, it.before, it.after) }

private class Window(val items: List<VirtualItem>, val total: Dp, val before: Dp, val after: Dp)

@Composable
private fun window(count: Int, itemSize: Dp, scroll: Any, position: () -> Int, viewport: () -> Int, offset: Dp, overscan: Int, keep: Int?): Window {
    val (size, before) = with(LocalDensity.current) { itemSize.toPx() to offset.toPx() }
    val range by remember(scroll, count, size, before, overscan) {
        derivedStateOf {
            // Until it can be measured, ten items.
            val length = viewport().takeIf { it > 0 }?.toFloat() ?: (size * 10)
            val at = position() - before
            val first = maxOf(0, floor(at / size).toInt() - overscan)
            first to maxOf(first, minOf(count, ceil((at + length) / size).toInt() + overscan))
        }
    }
    val kept = keep != null && keep in 0 until count
    val first = minOf(if (kept) minOf(range.first, keep!!) else range.first, count)
    val last = maxOf(first, minOf(if (kept) maxOf(range.second, keep!! + 1) else range.second, count))
    val items = (first until last).map { VirtualItem(it, itemSize * it, itemSize) }
    val total = itemSize * count
    return Window(items, total, itemSize * first, total - itemSize * last)
}
