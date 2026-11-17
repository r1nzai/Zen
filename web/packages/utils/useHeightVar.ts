import { RefObject, useLayoutEffect, useSyncExternalStore } from 'react';

// The fixed bars' heights, for what must clear them all (the toasts).
const heights = new Map<HTMLElement, number>();
const listeners = new Set<() => void>();
let total = 0;
const report = (el: HTMLElement, h: number | null) => {
    if (h === null) heights.delete(el);
    else heights.set(el, h);
    const next = [...heights.values()].reduce((a, b) => a + b, 0);
    if (next === total) return;
    total = next;
    listeners.forEach((l) => l());
};

/** How much of the bottom of the screen Zen's fixed bars (a TabBar, a PlayerBar) cover, in px. */
export function useBottomBars() {
    return useSyncExternalStore(
        (l) => {
            listeners.add(l);
            return () => listeners.delete(l);
        },
        () => total,
        () => 0,
    );
}

/**
 * Keeps a fixed bar's height in a CSS variable on its parent (0px while the bar
 * is hidden), so the bars and the page beside it can stack on it and pad for it.
 */
export function useHeightVar(ref: RefObject<HTMLElement | null>, name: `--${string}`) {
    useLayoutEffect(() => {
        const el = ref.current;
        const parent = el?.parentElement;
        if (!el || !parent) return;
        const set = () => {
            parent.style.setProperty(name, `${el.offsetHeight}px`);
            report(el, el.offsetHeight);
        };
        set();
        const observer = new ResizeObserver(set);
        observer.observe(el);
        return () => {
            observer.disconnect();
            parent.style.removeProperty(name);
            report(el, null);
        };
    }, [ref, name]);
}
