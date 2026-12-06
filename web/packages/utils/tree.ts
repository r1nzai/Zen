/** One visible row of a tree. */
export interface TreeRowData<T> {
    item: T;
    key: string;
    /** 0 for top-level rows. */
    depth: number;
    parentKey: string | null;
    hasChildren: boolean;
    expanded: boolean;
    /** Its place among its siblings (1-based), and how many siblings there are. */
    position: number;
    siblings: number;
}

interface TreeReaders<T> {
    getKey: (item: T) => string;
    /** Children of an item (undefined or empty for a leaf). */
    getChildren: (item: T) => readonly T[] | undefined;
}

/** Nodes with an `id` and `children` (a SortableTree's) are read as they are; any other shape needs its readers. */
export type FlattenTreeOptions<T> = {
    /** Whether a row with children shows them; all do by default. */
    isExpanded?: (key: string) => boolean;
} & (T extends { id: string; children?: readonly T[] } ? Partial<TreeReaders<T>> : TreeReaders<T>);

/** The rows to show, in order: a row's children follow it while it's expanded. */
export function flattenTree<T>(items: readonly T[], options?: FlattenTreeOptions<T>): TreeRowData<T>[] {
    const node = (item: T) => item as { id: string; children?: readonly T[] };
    return treeRows(
        items,
        options?.getKey ?? ((item) => node(item).id),
        options?.getChildren ?? ((item) => node(item).children),
        options?.isExpanded ?? (() => true),
    );
}

/** flattenTree, with its readers given (useTree's). */
export function treeRows<T>(
    items: readonly T[],
    getKey: (item: T) => string,
    getChildren: (item: T) => readonly T[] | undefined,
    isExpanded: (key: string) => boolean,
): TreeRowData<T>[] {
    const out: TreeRowData<T>[] = [];
    const walk = (list: readonly T[], depth: number, parentKey: string | null) =>
        list.forEach((item, i) => {
            const key = getKey(item);
            const children = getChildren(item);
            const hasChildren = !!children?.length;
            const expanded = hasChildren && isExpanded(key);
            out.push({ item, key, depth, parentKey, hasChildren, expanded, position: i + 1, siblings: list.length });
            if (expanded) walk(children!, depth + 1, key);
        });
    walk(items, 0, null);
    return out;
}
