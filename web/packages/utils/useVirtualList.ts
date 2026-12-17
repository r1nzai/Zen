import { RefObject, useLayoutEffect, useState } from 'react';

type Axis = 'x' | 'y';

// Until the list can be measured (hidden, or rendering on the server), assume ten items.
function rangeFor(scroll: number, view: number, size: number, overscan: number, count: number) {
    const length = view || size * 10;
    const first = Math.max(0, Math.floor(scroll / size) - overscan);
    return { first, last: Math.max(first, Math.min(count, Math.ceil((scroll + length) / size) + overscan)) };
}

function measure(el: HTMLElement, axis: Axis, offset: number) {
    // scrollLeft runs from 0 down to -max in right-to-left.
    return axis === 'y'
        ? { scroll: el.scrollTop - offset, view: el.clientHeight }
        : { scroll: Math.abs(el.scrollLeft) - offset, view: el.clientWidth };
}

export interface VirtualItem {
    index: number;
    /** Offset from the start of the list, in px. */
    start: number;
    size: number;
}

/** The items in view of one axis of `scrollRef`, each `size` px, and the room the others take. */
function useWindow(
    axis: Axis,
    count: number,
    size: number,
    scrollRef: RefObject<HTMLElement | null>,
    overscan: number,
    offset: number,
    keep: number | undefined,
) {
    const [range, setRange] = useState(() => rangeFor(-offset, 0, size, overscan, count));

    useLayoutEffect(() => {
        const el = scrollRef.current;
        if (!el) return;
        // Re-render only when an item enters or leaves the window, not on every pixel of scroll.
        const update = () => {
            const { scroll, view } = measure(el, axis, offset);
            const next = rangeFor(scroll, view, size, overscan, count);
            setRange((r) => (r.first === next.first && r.last === next.last ? r : next));
        };
        update();
        el.addEventListener('scroll', update, { passive: true });
        // Size changes when the list opens (a closed popover measures 0) or resizes.
        const resizes = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(update);
        resizes?.observe(el);
        return () => {
            el.removeEventListener('scroll', update);
            resizes?.disconnect();
        };
        // `count`: a shorter list (e.g. after filtering) clamps the scroll position.
    }, [axis, scrollRef, count, size, overscan, offset]);

    const kept = keep !== undefined && keep >= 0 && keep < count;
    const first = Math.min(kept ? Math.min(range.first, keep) : range.first, count);
    const last = Math.max(first, Math.min(kept ? Math.max(range.last, keep + 1) : range.last, count));
    const items: VirtualItem[] = [];
    for (let index = first; index < last; index++) {
        items.push({ index, start: index * size, size });
    }
    const totalSize = count * size;
    return { items, totalSize, before: first * size, after: totalSize - last * size };
}

/**
 * Windowing for a scrolling list whose rows all have the same height: only the
 * rows in view (plus `overscan` either side) are rendered. Position each item
 * absolutely at `start` inside a container `totalSize` px tall, and key each by
 * its `index`, so a shifting window moves rows instead of rebuilding them.
 */
export function useVirtualList({ count, itemHeight, scrollRef, overscan = 6, offset = 0, keep }: VirtualListOptions) {
    const { items, totalSize, before, after } = useWindow('y', count, itemHeight, scrollRef, overscan, offset, keep);
    return {
        items,
        totalSize,
        /** Space above the rendered rows (for a table: a TableSpacerRow of this height). */
        paddingTop: before,
        /** Space below the rendered rows. */
        paddingBottom: after,
    };
}

/**
 * Windowing for columns that all have the same width, scrolling sideways: only
 * the columns in view (plus `overscan` either side) are rendered. In a table,
 * render a TableSpacerCell `paddingStart` wide before them in every row and one
 * `paddingEnd` wide after. It can share a scroller with useVirtualList's rows.
 */
export function useVirtualColumns({
    count,
    itemWidth,
    scrollRef,
    overscan = 2,
    offset = 0,
    keep,
}: VirtualColumnsOptions) {
    const { items, totalSize, before, after } = useWindow('x', count, itemWidth, scrollRef, overscan, offset, keep);
    return {
        items,
        totalSize,
        /** Space before the rendered columns, at the start (left, or right in right-to-left). */
        paddingStart: before,
        /** Space after the rendered columns. */
        paddingEnd: after,
    };
}

export interface VirtualListOptions {
    count: number;
    /** Height of every row, in px. */
    itemHeight: number;
    /** The element that scrolls. */
    scrollRef: RefObject<HTMLElement | null>;
    /** Extra rows rendered above and below the visible ones, so fast scrolling doesn't show gaps. */
    overscan?: number;
    /** What scrolls above the first row, in px: a page header above a list in a scrolling page, say. */
    offset?: number;
    /**
     * A row to render even out of view, e.g. one being dragged (SortableList's
     * `onLiftedChange`); the rows between come too, so they stay one run.
     */
    keep?: number;
}

export interface VirtualColumnsOptions {
    count: number;
    /** Width of every column, in px. */
    itemWidth: number;
    /** The element that scrolls. */
    scrollRef: RefObject<HTMLElement | null>;
    /** Extra columns rendered either side of the visible ones, so fast scrolling doesn't show gaps. */
    overscan?: number;
    /** What comes before the first column, in px: a sticky first column's width, say. */
    offset?: number;
    /**
     * A column to render even out of view, e.g. one with a cell being edited;
     * the columns between come too, so they stay one run.
     */
    keep?: number;
}
