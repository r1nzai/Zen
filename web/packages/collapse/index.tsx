import { useMessages } from '@zen/locale-provider';
import Badge, { BadgeProps } from '@zen/badge';
import Popover, { PopoverContent, PopoverTrigger } from '@zen/popover';
import { cx } from '@zen/utils/cx';
import { useMergedRefs } from '@zen/utils/refs';
import { ComponentProps, ReactNode, useEffect, useLayoutEffect, useRef, useState } from 'react';

/**
 * A row showing as many items as fit on one line, and the rest behind a "+N"
 * button that opens them in a popover. It measures the items as rendered (any
 * content, font or style), and fits again whenever the row resizes. Its width
 * is the room it's given, not its items': size the row with className (e.g.
 * w-full, max-w-md, gap-1).
 */
export default function Collapse<T>({
    items,
    itemKey,
    children,
    moreLabel = '',
    badgeVariant = 'secondary',
    badgeClassName,
    className,
    ref,
    ...rest
}: CollapseProps<T>) {
    const m = useMessages();
    const rowRef = useRef<HTMLDivElement>(null);
    const mergedRef = useMergedRefs(rowRef, ref);
    // How many of these items fit, once measured.
    const [fitted, setFitted] = useState<{ key: string; count: number } | null>(null);
    const sizes = useRef({ items: [] as number[], more: 0, gap: 0 });
    const keyOf = (item: T) => {
        if (itemKey) return itemKey(item);
        if (typeof item === 'string' || typeof item === 'number') return String(item);
        throw new Error('Collapse: items other than strings and numbers need itemKey');
    };
    const keys = items.map(keyOf);
    const key = keys.join('\u0000');

    // Null while measuring, when every item is rendered (also in server HTML); new items measure again.
    const count = fitted?.key === key ? fitted.count : null;

    useLayoutEffect(() => {
        const row = rowRef.current;
        if (!row) return;
        const fit = () => {
            const { items: widths, more, gap } = sizes.current;
            const room = row.clientWidth;
            const all = widths.reduce((sum, w) => sum + w, 0) + gap * Math.max(0, widths.length - 1);
            if (all <= room) return widths.length;
            // As many as fit with the "+N" button after them.
            let used = more;
            let n = 0;
            while (n < widths.length && used + widths[n] + gap <= room) used += widths[n++] + gap;
            return n;
        };
        if (count === null) {
            const cells = Array.from(row.querySelectorAll<HTMLElement>(':scope > [data-collapse-item]'));
            const moreEl = row.querySelector<HTMLElement>(':scope > [data-collapse-more]');
            sizes.current = {
                items: cells.map((c) => c.offsetWidth),
                more: moreEl?.offsetWidth ?? 0,
                gap: parseFloat(getComputedStyle(row).columnGap) || 0,
            };
            setFitted({ key, count: fit() });
            return;
        }
        // Items keep their widths when the row resizes: fit again without re-measuring.
        if (typeof ResizeObserver === 'undefined') return;
        const observer = new ResizeObserver(() => setFitted({ key, count: fit() }));
        observer.observe(row);
        return () => observer.disconnect();
    }, [count, key]);

    // Web fonts arriving change the items' widths: measure again.
    useEffect(() => {
        let live = true;
        void document.fonts?.ready.then(() => live && setFitted(null));
        return () => {
            live = false;
        };
    }, []);

    const shown = count ?? items.length;
    const hidden = items.slice(shown);
    const label = (n: number) => `+${n}${moreLabel ? ` ${moreLabel}` : ''}`;

    return (
        <div
            {...rest}
            ref={mergedRef}
            // Else, in a table, hiding an item narrows its column, and it fits again and again.
            className={cx('zen__collapse flex min-w-0 items-center overflow-hidden [contain:inline-size]', className)}
        >
            {items.slice(0, shown).map((item, i) => (
                <span key={keys[i]} data-collapse-item className="flex shrink-0">
                    {children(item, i)}
                </span>
            ))}
            {count === null ? (
                // Measured at its widest (every item hidden), never seen.
                <span data-collapse-more aria-hidden className="invisible flex shrink-0">
                    <Badge variant={badgeVariant} className={badgeClassName}>
                        {label(items.length)}
                    </Badge>
                </span>
            ) : (
                hidden.length > 0 && (
                    <Popover>
                        <PopoverTrigger
                            data-collapse-more
                            // Its own control: a click doesn't also reach what the row sits in (a Combobox field).
                            onClick={(e) => e.stopPropagation()}
                            className="flex shrink-0 rounded-md"
                            aria-label={m.showMore(label(hidden.length).slice(1))}
                        >
                            <Badge variant={badgeVariant} className={cx('cursor-pointer', badgeClassName)}>
                                {label(hidden.length)}
                            </Badge>
                        </PopoverTrigger>
                        <PopoverContent aria-label={label(hidden.length).slice(1)}>
                            <div className="grid max-h-60 grid-flow-row grid-cols-2 gap-3 overflow-auto p-2">
                                {hidden.map((item, i) => (
                                    <span key={keys[shown + i]} className="flex">
                                        {children(item, shown + i)}
                                    </span>
                                ))}
                            </div>
                        </PopoverContent>
                    </Popover>
                )
            )}
        </div>
    );
}

/** Other props (data-*, an id) go on the row. */
export type CollapseProps<T> = CollapseBaseProps<T> &
    (T extends string | number
        ? { /** Each item's key; strings and numbers are their own. */ itemKey?: (item: T) => string }
        : { /** Each item's key, unique among them. */ itemKey: (item: T) => string });

interface CollapseBaseProps<T> extends Omit<ComponentProps<'div'>, 'children'> {
    items: readonly T[];
    /** Renders one item (in the row, or in the popover when it doesn't fit). */
    children: (item: T, index: number) => ReactNode;
    /** Text after the count on the "+N" button, e.g. "tags". */
    moreLabel?: string;
    badgeVariant?: BadgeProps['variant'];
    /** Classes for the "+N" badge. */
    badgeClassName?: string;
    /** Classes for the row: its width, and the gap between items. */
    className?: string;
}
