import { handOff } from '@zen/utils/popupMotion';
import type { PointerEvent as ReactPointerEvent } from 'react';

/** One tooltip, to the page's one that shows. */
export interface Tip {
    id: string;
    /** How long the pointer rests on the trigger before it opens. */
    delay: number;
    trigger: HTMLElement | null;
}

/** A pointer moving less than this rests. */
const STILL = 4;
/** After the pointer leaves: how long it stays, and how long another opens at once. */
const CLOSE_MS = 100;
const GRACE_MS = 300;

/** The one showing, or that did last. */
let at: Tip | null = null;
let open = false;
/** Under the pointer, the innermost last. */
let over: Tip[] = [];
let onPanel = false;
let byFocus = false;
/** Pressed, or come to with a button down: closed until the pointer leaves. */
const shut = new Set<Tip>();
let waiting: { for: Tip; x: number; y: number } | null = null;
let timer = 0;
/** While it runs, one opens at once. */
let grace = 0;
/** Where the trigger was as it opened, and whether something may have scrolled it since. */
let placed = { x: 0, y: 0 };
let stirred = false;
/** Where the pointer was last. */
let pointer = { x: 0, y: 0 };
/** What had the focus as the window lost it: getting it back isn't the keyboard's doing. */
let away: Element | null = null;

const panelOf = (tip: Tip | null) => tip && document.getElementById(tip.id);

function stopWaiting() {
    clearTimeout(timer);
    waiting = null;
}

function noGrace() {
    clearTimeout(grace);
    grace = 0;
}

/** None opens on a trigger whose own menu is open. */
function mayShow({ trigger }: Tip) {
    const menu = '[data-popup-open]';
    return !!trigger?.isConnected && !trigger.matches(menu) && !trigger.querySelector(menu);
}

/** Opens at `tip`'s trigger, or moves on to it from where it still shows. */
function show(tip: Tip, focused: boolean) {
    stopWaiting();
    noGrace();
    const from = at === tip ? null : panelOf(at);
    const to = panelOf(tip);
    const box = tip.trigger?.getBoundingClientRect();
    at = tip;
    byFocus = focused;
    stirred = false;
    placed = { x: box?.x ?? 0, y: box?.y ?? 0 };
    open = true;
    // Its closing may still be fading.
    const moves = !!from && !!to && from.getBoundingClientRect().width > 0;
    to?.toggleAttribute('data-zen-handed', moves);
    if (moves) {
        handOff(from, to);
        from.toggleAttribute('data-zen-handed', true);
    }
    try {
        to?.showPopover?.();
    } catch {
        // Already open.
    }
    hide(from);
}

function hide(panel: HTMLElement | null) {
    try {
        panel?.hidePopover?.();
    } catch {
        // Already hidden.
    }
}

function fade() {
    open = false;
    byFocus = false;
    onPanel = false;
    const panel = panelOf(at);
    panel?.removeAttribute('data-zen-handed');
    hide(panel);
}

/** Closes at once, with no grace for the next. */
function close() {
    stopWaiting();
    noGrace();
    if (open) fade();
}

/** Acts on where the pointer is now. */
function settle() {
    const inner = over.at(-1);
    const tip = inner && !shut.has(inner) && mayShow(inner) ? inner : null;
    if (!tip) {
        stopWaiting();
        if (!open || byFocus || onPanel) return;
        clearTimeout(grace);
        grace = window.setTimeout(noGrace, GRACE_MS);
        timer = window.setTimeout(fade, CLOSE_MS);
    } else if (open && at === tip) {
        stopWaiting();
        noGrace();
    } else if (open || grace || !tip.delay) {
        show(tip, false);
    } else if (waiting?.for !== tip) {
        wait(tip);
    }
}

function wait(tip: Tip) {
    stopWaiting();
    waiting = { for: tip, ...pointer };
    timer = window.setTimeout(() => {
        waiting = null;
        if (over.at(-1) === tip && mayShow(tip)) show(tip, false);
    }, tip.delay);
}

const pointOf = (e: { clientX: number; clientY: number }) => ({ x: e.clientX, y: e.clientY });

export function setDelay(tip: Tip, ms: number) {
    tip.delay = ms;
}

export function pointIn(tip: Tip, e: ReactPointerEvent<HTMLElement>) {
    tip.trigger = e.currentTarget;
    pointer = pointOf(e);
    over = [...over.filter((t) => t !== tip), tip];
    if (e.buttons) shut.add(tip);
    settle();
}

export function pointOut(tip: Tip) {
    if (!over.includes(tip)) return;
    over = over.filter((t) => t !== tip);
    shut.delete(tip);
    settle();
}

export function panelIn(tip: Tip) {
    if (at !== tip || !open) return;
    onPanel = true;
    settle();
}

export function panelOut(tip: Tip) {
    if (at !== tip) return;
    onPanel = false;
    settle();
}

export function focusIn(tip: Tip, trigger: HTMLElement) {
    tip.trigger = trigger;
    const back = away === trigger;
    away = null;
    // Keyboard focus only: a click focusing the trigger shouldn't pop it open.
    if (!back && trigger.matches(':focus-visible') && mayShow(tip)) show(tip, true);
}

export function focusOut(tip: Tip, trigger: Element, to: EventTarget | null) {
    if (trigger.contains(document.activeElement)) away = trigger;
    // Another trigger getting it takes it on from here, before it has begun to fade.
    if (at === tip && open && byFocus && !trigger.contains(to as Node | null)) close();
}

function onPointerMove(e: PointerEvent) {
    const tip = over.at(-1);
    if (!tip || e.pointerType === 'touch') return;
    pointer = pointOf(e);
    if (waiting) {
        if (Math.hypot(pointer.x - waiting.x, pointer.y - waiting.y) > STILL) wait(waiting.for);
    } else if (!open) settle();
}

function onPointerDown(e: PointerEvent) {
    const target = e.target as Node;
    for (const tip of over) if (tip.trigger?.contains(target)) shut.add(tip);
    if (!panelOf(at)?.contains(target)) close();
}

function onKeyDown(e: KeyboardEvent) {
    stirred = true;
    if (e.key !== 'Escape' || !open) return;
    if (at && over.includes(at)) shut.add(at);
    close();
}

function onScroll() {
    if (waiting) wait(waiting.for);
    if (!open || !stirred) return;
    const box = at?.trigger?.getBoundingClientRect();
    if (box && (box.x !== placed.x || box.y !== placed.y)) close();
}

/** A menu, popover or dialog opening takes its place. */
function onToggle(e: Event) {
    const opened = e.target as HTMLElement;
    if ((e as ToggleEvent).newState === 'open' && (opened.popover === 'auto' || opened.localName === 'dialog')) close();
}

function onWheel() {
    stirred = true;
}

const LISTENERS: [EventTarget, string, (e: never) => void][] =
    typeof document === 'undefined'
        ? []
        : [
              [document, 'pointermove', onPointerMove],
              [document, 'pointerdown', onPointerDown],
              [document, 'keydown', onKeyDown],
              [document, 'wheel', onWheel],
              [document, 'touchmove', onWheel],
              [document, 'scroll', onScroll],
              [document, 'beforetoggle', onToggle],
              [window, 'blur', close],
          ];
let mounted = 0;

/** Watches the page for `tip` until what it returns is called. */
export function watch(tip: Tip) {
    // By its mark: with `asChild` the element, and its ref, are the child's own.
    tip.trigger = document.querySelector<HTMLElement>(`[data-zen-anchor="${tip.id}"]`);
    if (!mounted++)
        for (const [on, type, f] of LISTENERS)
            on.addEventListener(type, f as EventListener, { capture: true, passive: true });
    return () => {
        if (at === tip) {
            close();
            at = null;
        }
        pointOut(tip);
        tip.trigger = null;
        if (!--mounted)
            for (const [on, type, f] of LISTENERS) on.removeEventListener(type, f as EventListener, { capture: true });
    };
}
