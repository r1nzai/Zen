import { CSSProperties, RefObject, useCallback, useEffect, useId, useRef, useState } from 'react';

import { popupMotion } from './popupMotion';
import { useIsoLayoutEffect } from './useIsoLayoutEffect';

/**
 * A popup anchored to a trigger, on the native Popover API: opens below the
 * trigger (flipping above if there's no room), closes on outside click and
 * Escape, and returns focus to the trigger. Spread `triggerProps` on the
 * trigger button and `popupProps` on the popup element.
 */
export function useAnchoredPopup<T extends HTMLElement = HTMLDivElement>({
    align = 'start',
    offset = 4,
    matchWidth = false,
    onOpenChange,
}: AnchoredPopupOptions = {}) {
    const id = `zen__popup-${useId().replace(/[^\w-]/g, '')}`;
    const popupRef = useRef<T>(null);
    const [open, setOpenState] = useState(false);
    const onOpenChangeRef = useRef(onOpenChange);
    useIsoLayoutEffect(() => {
        onOpenChangeRef.current = onOpenChange;
    });
    // Opening from code and the browser's toggle event both report here; repeats are ignored.
    const lastOpen = useRef(false);
    const report = useCallback((next: boolean) => {
        setOpenState(next);
        if (lastOpen.current === next) return;
        lastOpen.current = next;
        onOpenChangeRef.current?.(next);
    }, []);

    const setOpen = useCallback(
        (next: boolean) => {
            const popup = popupRef.current;
            if (!popup) return;
            try {
                if (next) popup.showPopover?.();
                else popup.hidePopover?.();
            } catch {
                // Already in that state.
            }
            // The toggle event reports it too, but asynchronously (and not at all in older browsers).
            report(next);
        },
        [report],
    );

    useAnchorFallback(popupRef);

    useEffect(() => {
        const popup = popupRef.current;
        if (!popup) return;
        const onToggle = (e: Event) => report((e as ToggleEvent).newState === 'open');
        popup.addEventListener('toggle', onToggle);
        return () => popup.removeEventListener('toggle', onToggle);
    }, [report]);

    const triggerProps = {
        popoverTarget: id,
        'aria-expanded': open,
        'aria-controls': id,
        'data-popup-open': open || undefined,
        ...anchorFor(id),
    };

    const popupProps = {
        ref: popupRef,
        id,
        popover: 'auto' as const,
        style: anchoredStyle(id, { align, offset, width: matchWidth ? 'at-least' : undefined }),
    };

    return { id, open, setOpen, triggerProps, popupProps, popupRef };
}

/** Makes an element the anchor its popup (`id`) is placed against. Spread it on the trigger. */
export function anchorFor(id: string) {
    return { 'data-zen-anchor': id, style: { anchorName: `--${id}` } as CSSProperties };
}

/**
 * The popup's position: below the trigger (above it if there's no room below),
 * lined up with its start or end edge, or centred on it; `width` makes it as
 * wide as the trigger, or at least as wide. `side: 'beside'` puts it after the
 * trigger instead (before it if there's no room), its top level with the
 * trigger's, as a submenu opens; `align` then lines up the tops (start), the
 * middles (center, as a tooltip beside an icon) or the bottoms (end). For parts that take their own `align`/`offset`
 * (PopoverContent, MenuContent). The same choices are kept as custom
 * properties, for placing it where anchor positioning isn't supported.
 */
export function anchoredStyle(
    id: string,
    { align = 'start', offset = 4, width, side = 'below', edge }: AnchorOptions = {},
): CSSProperties {
    // A fallback is only taken where the popup fits its area, so the areas run to
    // the viewport's edges: a `center` column is only as wide as the trigger, and
    // a popup wider than that would fit nowhere and never flip.
    const area =
        side === 'beside'
            ? { start: 'inline-end span-block-end', end: 'inline-end span-block-start', center: 'inline-end' }[align]
            : {
                  start: 'block-end span-inline-end',
                  end: 'block-end span-inline-start',
                  center: 'block-end span-all',
              }[align];
    return {
        positionAnchor: `--${id}`,
        positionArea: area,
        ...(align === 'center' &&
            (side === 'beside' ? { alignSelf: 'anchor-center' } : { justifySelf: 'anchor-center' })),
        positionTryFallbacks:
            align !== 'center'
                ? 'flip-inline, flip-block, flip-block flip-inline'
                : side === 'beside'
                  ? 'flip-inline'
                  : 'flip-block',
        inset: 'auto',
        ...(edge !== undefined && edgeInset(side, align, offset, edge)),
        ...(width === 'at-least' && { minWidth: 'anchor-size(width)' }),
        ...(width === 'match' && { width: 'anchor-size(width)', minWidth: 0 }),
        '--zen-anchor': id,
        '--zen-anchor-align': align,
        '--zen-anchor-offset': offset,
        '--zen-anchor-width': width ?? 'auto',
        '--zen-anchor-side': side,
    } as CSSProperties;
}

/**
 * Keeps a popup `edge` from the viewport: its area runs to the edges, less these. Toward the
 * trigger there's none, and the gap, a margin on both sides, counts at the far one. They flip with it.
 */
function edgeInset(side: 'below' | 'beside', align: string, offset: number, edge: number): CSSProperties {
    const away = Math.max(0, edge - offset);
    const [start, end] = { start: [0, edge], end: [edge, 0], center: [edge, edge] }[align]!;
    return side === 'beside'
        ? { inset: `${start}px 0 ${end}px`, insetInlineEnd: away }
        : { inset: `0 0 ${away}px`, insetInlineStart: start, insetInlineEnd: end };
}

interface AnchorOptions {
    align?: 'start' | 'end' | 'center';
    offset?: number;
    width?: 'match' | 'at-least';
    side?: 'below' | 'beside';
    /** The least it keeps from the viewport's edges, in px. */
    edge?: number;
}

/*
 * Browsers without CSS anchor positioning (Safari before 26, Chrome before 129,
 * which only had part of it) would leave a popup away from its trigger. There,
 * it's placed from the trigger's box instead, the way the CSS would: below it,
 * or above when there's no room below, aligned and sized as anchoredStyle says,
 * kept on screen, and following scrolls and resizes while open. So is a popup
 * whose trigger is inside a fixed box (a submenu's item, in its open menu) where
 * the browser misplaces those: WebKit moves it by the page's scroll.
 */
let native: boolean | undefined;
const nativeAnchors = () => (native ??= typeof CSS !== 'undefined' && !!CSS.supports?.('position-area: block-end'));

// Only measurable while the page is scrolled: until then, nothing is misplaced.
let fixedBroken: boolean | undefined;
function fixedAnchorsBroken() {
    if (fixedBroken !== undefined) return fixedBroken;
    if (!window.scrollX && !window.scrollY) return false;
    const box = document.createElement('div');
    box.style.cssText = 'position:fixed;top:0;left:0;visibility:hidden';
    const anchor = document.createElement('div');
    anchor.style.cssText = 'anchor-name:--zen-anchor-probe;width:1px;height:1px';
    const placed = document.createElement('div');
    placed.style.cssText =
        'position:fixed;inset:auto;position-anchor:--zen-anchor-probe;position-area:block-end;visibility:hidden;width:1px;height:1px';
    box.append(anchor);
    document.body.append(box, placed);
    fixedBroken = Math.abs(placed.getBoundingClientRect().top - anchor.getBoundingClientRect().bottom) > 1;
    box.remove();
    placed.remove();
    return fixedBroken;
}

function triggerOf(popup: HTMLElement) {
    const id = popup.style.getPropertyValue('--zen-anchor').trim();
    return id ? document.querySelector(`[data-zen-anchor="${id}"]`) : null;
}

function inFixedBox(el: Element) {
    for (let e = el.parentElement; e; e = e.parentElement) if (getComputedStyle(e).position === 'fixed') return true;
    return false;
}

export function useAnchorFallback(ref: RefObject<HTMLElement | null>) {
    useEffect(() => {
        const popup = ref.current;
        if (!popup) return;
        const ours = () => !nativeAnchors() || fixedAnchorsBroken();
        let frame = 0;
        const schedule = () => {
            frame ||= requestAnimationFrame(() => {
                frame = 0;
                if (ours()) placeAgainstTrigger(popup);
            });
        };
        const resizes = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(schedule);
        const stop = () => {
            window.removeEventListener('scroll', schedule, { capture: true });
            window.removeEventListener('resize', schedule);
            resizes?.disconnect();
            cancelAnimationFrame(frame);
            frame = 0;
        };
        const onToggle = (e: Event) => {
            stop();
            if ((e as ToggleEvent).newState !== 'open') return;
            const trigger = triggerOf(popup);
            if (nativeAnchors() && !(trigger && inFixedBox(trigger))) return;
            if (ours()) placeAgainstTrigger(popup);
            window.addEventListener('scroll', schedule, { capture: true, passive: true });
            window.addEventListener('resize', schedule, { passive: true });
            resizes?.observe(popup);
        };
        popup.addEventListener('toggle', onToggle);
        return () => {
            popup.removeEventListener('toggle', onToggle);
            stop();
        };
    }, [ref]);
    // After the placing above, so it measures where the popup ended up.
    useEffect(() => {
        const popup = ref.current;
        if (!popup) return;
        return popupMotion(popup, () => {
            if (!nativeAnchors() || fixedAnchorsBroken()) placeAgainstTrigger(popup);
        });
    }, [ref]);
}

const EDGE = 8; // kept this far inside the viewport

function placeAgainstTrigger(popup: HTMLElement) {
    const trigger = triggerOf(popup);
    if (!trigger) return;
    const align = popup.style.getPropertyValue('--zen-anchor-align').trim() || 'start';
    const offset = Number(popup.style.getPropertyValue('--zen-anchor-offset')) || 0;
    const width = popup.style.getPropertyValue('--zen-anchor-width').trim();
    const beside = popup.style.getPropertyValue('--zen-anchor-side').trim() === 'beside';
    const t = trigger.getBoundingClientRect();
    const s = popup.style;
    // Where only part of anchor positioning exists, what there is would fight this placement.
    for (const prop of ['position-anchor', 'position-area', 'position-try-fallbacks']) s.removeProperty(prop);
    // Measured at the viewport's corner, so its own width isn't squeezed by where it was.
    s.inset = '0 auto auto 0';
    if (width === 'match') s.width = `${t.width}px`;
    if (width === 'at-least') s.minWidth = `${t.width}px`;
    const p = { width: popup.offsetWidth, height: popup.offsetHeight };
    const vw = document.documentElement.clientWidth;
    const vh = document.documentElement.clientHeight;
    const rtl = getComputedStyle(trigger).direction === 'rtl';
    // By the edge nearest the trigger: the margin (theme.css) is the gap, and animates.
    if (beside) {
        const fitsRight = t.right + offset + p.width <= vw - EDGE;
        const fitsLeft = t.left - offset - p.width >= EDGE;
        const right = rtl ? fitsRight && !fitsLeft : fitsRight || !fitsLeft;
        const up =
            align === 'end' || (align === 'start' && t.top + p.height > vh - EDGE && t.bottom - p.height >= EDGE);
        const top = align === 'center' ? t.top + (t.height - p.height) / 2 : up ? t.bottom - p.height : t.top;
        s.left = right ? `${t.right}px` : 'auto';
        s.right = right ? 'auto' : `${vw - t.left}px`;
        s.top = `${Math.max(EDGE, Math.min(top, vh - p.height - EDGE))}px`;
        s.bottom = 'auto';
        return;
    }
    const flip = t.bottom + offset + p.height > vh - EDGE && t.top - offset - p.height >= EDGE;
    const start = rtl ? t.right - p.width : t.left;
    const end = rtl ? t.left : t.right - p.width;
    const left = align === 'center' ? t.left + (t.width - p.width) / 2 : align === 'end' ? end : start;
    s.top = flip ? 'auto' : `${t.bottom}px`;
    s.bottom = flip ? `${vh - t.top}px` : 'auto';
    s.left = `${Math.max(EDGE, Math.min(left, vw - p.width - EDGE))}px`;
}

export interface AnchoredPopupOptions {
    /** Line the popup up with the trigger's start (default) or end edge, or centre it. */
    align?: 'start' | 'end' | 'center';
    /** Gap below the trigger, in px. */
    offset?: number;
    /** At least as wide as the trigger (e.g. a select's list). */
    matchWidth?: boolean;
    onOpenChange?: (open: boolean) => void;
}
