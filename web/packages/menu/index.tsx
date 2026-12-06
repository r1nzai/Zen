import { useLocale, useMessages } from '@zen/locale-provider';
import CheckMicro from '@zen/icons/micro/check';
import ChevronRightMicro from '@zen/icons/micro/chevron-right';
import { cx } from '@zen/utils/cx';
import { readingKey } from '@zen/utils/direction';
import { createPortal } from 'react-dom';
import { useTypeahead } from '@zen/utils/typeahead';
import { useGraphicsMode } from '@zen/utils/graphics';
import { useMergedRefs } from '@zen/utils/refs';
import { isShortcut } from '@zen/utils/keys';
import { moveFocus, rovingItems, useRovingTabIndex } from '@zen/utils/roving';
import { Slot } from '@zen/utils/slot';
import { useSheetSwipe } from '@zen/utils/swipe';
import { useControllable } from '@zen/utils/useControllable';
import { anchoredStyle, anchorFor, useAnchoredPopup } from '@zen/utils/useAnchoredPopup';
import {
    ComponentProps,
    createContext,
    KeyboardEvent,
    MouseEvent,
    PointerEvent,
    ReactNode,
    RefObject,
    useContext,
    useEffect,
    useEffectEvent,
    useId,
    useRef,
    useState,
} from 'react';
import { useIsoLayoutEffect } from '@zen/utils/useIsoLayoutEffect';

/** Inside a Menubar: how to open each of its menus, by trigger id. Its triggers are its items. */
const MenubarContext = createContext<Map<string, (edge: 'first' | 'last') => void> | null>(null);
const BAR_TRIGGER = '[data-zen-menubar-trigger]';

/** Closes the menu; items call it when chosen. */
const CloseContext = createContext<() => void>(() => {});

/** Inside a MenuContent with `sheet`: its submenus are sheets too. */
const SheetContext = createContext(false);

/** Whether a menu is showing as a sheet right now (theme.css decides, by the screen's width). */
const isSheet = (menu: Element | null | undefined) =>
    !!menu?.hasAttribute('data-zen-sheet') && getComputedStyle(menu).getPropertyValue('--zen-sheet').trim() === '1';

/** While a menu is open as a sheet, a finger swiping it down closes the whole menu. */
function useMenuSheetSwipe(menu: RefObject<HTMLElement | null>, open: boolean) {
    const close = useContext(CloseContext);
    const [sheet, setSheet] = useState(false);
    useIsoLayoutEffect(() => setSheet(open && isSheet(menu.current)), [open, menu]);
    useSheetSwipe(menu, sheet ? 'bottom' : undefined, close);
}

interface MenuContextValue {
    popup: ReturnType<typeof useAnchoredPopup<HTMLDivElement>>;
    triggerId: string;
    /** Where a context menu was asked for; it opens there instead of under a button. */
    point: Point | null;
    openAt: (point: Point) => void;
    /** Opens it from its trigger by keyboard, at its first or last item. */
    openFrom: (edge: 'first' | 'last') => void;
}

interface Point {
    x: number;
    y: number;
    /** The MenuContextTrigger it was asked from. */
    from: string;
    /** The pointer still pressing, when it opens on a press. */
    pointerId?: number;
}

const MenuContext = createContext<MenuContextValue | null>(null);

function useMenu(part: string) {
    const ctx = useContext(MenuContext);
    if (!ctx) throw new Error(`<${part}> must be inside <Menu>`);
    return ctx;
}

/**
 * A list of actions that opens from a button: a native popover, so outside
 * clicks and Escape close it and focus returns to the button. Arrow keys, Home
 * and End move between items. Put a MenuTrigger (its content is yours: an icon,
 * an avatar, a label) and a MenuContent inside; fill the content with MenuItem,
 * MenuSeparator and MenuHeader. For a context menu, put a MenuContextTrigger
 * around what it's for instead of a MenuTrigger.
 */
export default function Menu({ open, defaultOpen = false, onOpenChange, children }: MenuProps) {
    useGraphicsMode();
    const triggerId = useId();
    const [point, setPoint] = useState<Point | null>(null);
    // Opened at a point, nothing gets focus back natively: whatever had it does.
    const returnTo = useRef<HTMLElement | null>(null);
    const isOpen = useRef(false);
    const openEdge = useRef<'first' | 'last' | null>(null);
    const popup = useAnchoredPopup<HTMLDivElement>({
        onOpenChange: (open) => {
            isOpen.current = open;
            const menu = popup.popupRef.current;
            const items = menu ? itemsOf(menu) : [];
            const edge = openEdge.current;
            openEdge.current = null;
            // At an item when opened by an arrow key; else the menu itself, so arrow keys work without highlighting an item for mouse users.
            if (open) (edge ? items[edge === 'first' ? 0 : items.length - 1] : menu)?.focus();
            else forgetPoint();
            if (!open && returnTo.current) {
                const active = document.activeElement;
                if (!active || active === document.body || popup.popupRef.current?.contains(active))
                    returnTo.current.focus();
                returnTo.current = null;
            }
            onOpenChange?.(open);
        },
    });
    // Without its anchor while fading out, it would jump to the page's corner.
    const forgetPoint = () => {
        const menu = popup.popupRef.current;
        const fading = menu?.getAnimations?.() ?? [];
        void Promise.allSettled(fading.map((a) => a.finished)).then(() => {
            if (!isOpen.current) setPoint(null);
        });
    };
    // Opens once the point it's anchored to is on the page.
    useIsoLayoutEffect(() => {
        if (!point) return;
        popup.setOpen(true);
        // Else letting go counts as a click outside, and closes it.
        if (point.pointerId !== undefined) {
            try {
                popup.popupRef.current?.setPointerCapture(point.pointerId);
            } catch {
                // Already let go.
            }
        }
    }, [point]);
    const openAt = (at: Point) => {
        returnTo.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
        setPoint({ ...at });
    };
    const openFrom = (edge: 'first' | 'last') => {
        const menu = popup.popupRef.current;
        if (popup.open && menu) {
            itemsOf(menu)
                .at(edge === 'first' ? 0 : -1)
                ?.focus();
            return;
        }
        openEdge.current = edge;
        // Opened from code, the browser won't give focus back to the trigger on Escape.
        returnTo.current = document.getElementById(triggerId);
        popup.setOpen(true);
    };
    // Opened from code, the browser won't give focus back to the trigger on Escape.
    const { setOpen } = popup;
    const follow = useEffectEvent((next: boolean) => {
        if (next) returnTo.current = document.getElementById(triggerId);
        setOpen(next);
    });
    useEffect(() => {
        if (open !== undefined) follow(open);
    }, [open]);
    const [openAtFirst] = useState(defaultOpen);
    useEffect(() => {
        if (openAtFirst) follow(true);
    }, [openAtFirst]);
    const bar = useContext(MenubarContext);
    useEffect(() => {
        bar?.set(triggerId, openFrom);
        return () => void bar?.delete(triggerId);
    });
    return (
        <MenuContext.Provider value={{ popup, triggerId, point, openAt, openFrom }}>
            <CloseContext.Provider value={() => popup.setOpen(false)}>{children}</CloseContext.Provider>
        </MenuContext.Provider>
    );
}

/**
 * The button that opens the menu (↓ or ↑ opens it at its first or last item).
 * Give it an `aria-label` when it shows only an icon or avatar; the menu is
 * named after it. In a Menubar it's one of the bar's items, and looks it. With
 * `asChild`, your own button instead.
 */
export function MenuTrigger({ asChild, style, onKeyDown, onPointerEnter, children, ...rest }: MenuTriggerProps) {
    const { popup, triggerId, point, openFrom } = useMenu('MenuTrigger');
    const inBar = !!useContext(MenubarContext);
    const props = {
        id: triggerId,
        'aria-haspopup': 'menu' as const,
        ...popup.triggerProps,
        // Opened by a MenuContextTrigger, not by this button.
        ...(point && { 'aria-expanded': false, 'data-popup-open': undefined }),
        ...(inBar && { role: 'menuitem', 'data-zen-menubar-trigger': '' }),
        ...rest,
        className: cx(inBar && BAR_LOOK, rest.className),
        style: { ...popup.triggerProps.style, ...style },
        onKeyDown: (e: KeyboardEvent<HTMLButtonElement>) => {
            onKeyDown?.(e);
            if (e.defaultPrevented || (e.key !== 'ArrowDown' && e.key !== 'ArrowUp')) return;
            e.preventDefault();
            openFrom(e.key === 'ArrowDown' ? 'first' : 'last');
        },
        // In a menubar with one of its menus open, pointing at another switches to it.
        onPointerEnter: (e: PointerEvent<HTMLButtonElement>) => {
            onPointerEnter?.(e);
            const bar = inBar && e.currentTarget.closest('[role="menubar"]');
            if (!bar || popup.open || e.pointerType === 'touch') return;
            if (bar.querySelector('[data-zen-menubar-trigger][data-popup-open]')) {
                popup.setOpen(true);
                e.currentTarget.focus();
            }
        },
    };
    if (asChild) return <Slot {...(props as unknown as ComponentProps<'a'>)}>{children}</Slot>;
    return (
        <button type="button" {...props} className={cx('cursor-pointer', props.className)}>
            {children}
        </button>
    );
}

/**
 * The menu panel: glass, below the button (above it if there's no room), lined
 * up with its end edge by default (its start edge in a Menubar). A context menu opens from the pointer
 * instead; name it with `aria-label`.
 */
export function MenuContent({ align, offset, sheet, ref, className, style, children, ...rest }: MenuContentProps) {
    const { popup, triggerId, point } = useMenu('MenuContent');
    const refs = useMergedRefs(popup.popupRef, ref);
    useMenuSheetSwipe(popup.popupRef, !!sheet && popup.open);
    const bar = useContext(MenubarContext);
    // Under its label in a menubar, as menus there do; under a button's end edge otherwise.
    align ??= point || bar ? 'start' : 'end';
    offset ??= point ? 2 : 6;
    const onKeyDown = useMenuKeys();
    // In a menubar, the arrows across go to the menu beside this one, open at its first item.
    const nextInBar = (e: KeyboardEvent<HTMLDivElement>) => {
        if (e.defaultPrevented || isShortcut(e) || (e.target as Element).closest('[role="menu"]') !== e.currentTarget)
            return;
        const key = readingKey(e.key, e.currentTarget);
        if (key !== 'ArrowLeft' && key !== 'ArrowRight') return;
        const trigger = document.getElementById(triggerId);
        const row = trigger?.closest<HTMLElement>('[role="menubar"]');
        if (!trigger || !row) return;
        const triggers = rovingItems(row, BAR_TRIGGER);
        const next =
            triggers[(triggers.indexOf(trigger) + (key === 'ArrowRight' ? 1 : -1) + triggers.length) % triggers.length];
        if (!next || next === trigger) return;
        e.preventDefault();
        next.focus();
        bar?.get(next.id)?.('first');
    };

    return (
        <div
            aria-labelledby={point ? undefined : triggerId}
            {...rest}
            {...popup.popupProps}
            ref={refs}
            role="menu"
            tabIndex={-1}
            data-zen-sheet={sheet || undefined}
            onKeyDown={(e) => {
                rest.onKeyDown?.(e);
                onKeyDown(e);
                if (bar) nextInBar(e);
            }}
            style={{ ...anchoredStyle(popup.id, { align, offset }), ...style }}
            className={cx(
                'zen__popover glass glass-blur text-foreground min-w-44 rounded-xl p-1.5 outline-hidden',
                className,
            )}
        >
            {sheet && <SheetGrip />}
            <SheetContext.Provider value={!!sheet}>{children}</SheetContext.Provider>
        </div>
    );
}

/** Says a sheet came up from the bottom edge. */
function SheetGrip() {
    return <div aria-hidden className="zen__sheet-only bg-tint/20 mx-auto mt-0.5 mb-2 h-1 w-10 rounded-full" />;
}

/** How long a finger rests before a context menu opens, where the browser doesn't open one (iOS). */
const LONG_PRESS = 500;
const SLOP = 8;

/**
 * What a context menu is for, e.g. a row or a card: right-click (or the
 * keyboard's menu key, or Shift+F10) opens the Menu where the pointer is, and
 * so does a long press on a phone. While its menu is open it has
 * `data-popup-open`, to show what the menu is for. With `asChild`, your own
 * element instead of a div.
 */
export function MenuContextTrigger({
    asChild,
    disabled,
    className,
    onContextMenu,
    onPointerDown,
    onClickCapture,
    children,
    ...rest
}: MenuContextTriggerProps) {
    const { popup, point, openAt } = useMenu('MenuContextTrigger');
    const id = useId();
    const asked = point?.from === id;
    const press = useRef<{ x: number; y: number; timer: number } | null>(null);
    const pressed = useRef(false);
    const endPress = () => {
        if (press.current) clearTimeout(press.current.timer);
        press.current = null;
    };
    useEffect(() => endPress, []);

    const props = {
        ...rest,
        className: cx('[-webkit-touch-callout:none]', className),
        'data-popup-open': (asked && popup.open) || undefined,
        onContextMenu: (e: MouseEvent<HTMLElement>) => {
            onContextMenu?.(e as MouseEvent<HTMLDivElement>);
            if (disabled || e.defaultPrevented) return;
            e.preventDefault();
            endPress();
            if (popup.open) return;
            // From the keyboard there's no pointer: open at what's focused.
            if (e.clientX === 0 && e.clientY === 0) {
                const box = (e.target as Element).getBoundingClientRect();
                openAt({ x: box.left, y: box.bottom, from: id });
            } else {
                const native = e.nativeEvent;
                const pointerId =
                    'pointerId' in native && e.buttons ? (native as globalThis.PointerEvent).pointerId : undefined;
                openAt({ x: e.clientX, y: e.clientY, from: id, pointerId });
            }
        },
        onPointerDown: (e: PointerEvent<HTMLElement>) => {
            onPointerDown?.(e as PointerEvent<HTMLDivElement>);
            pressed.current = false;
            if (disabled || e.pointerType !== 'touch' || !e.isPrimary) return;
            const at = { x: e.clientX, y: e.clientY, from: id, pointerId: e.pointerId };
            const el = e.currentTarget;
            const move = (m: globalThis.PointerEvent) => {
                if (Math.hypot(m.clientX - at.x, m.clientY - at.y) > SLOP) stop();
            };
            const stop = () => {
                endPress();
                el.removeEventListener('pointermove', move);
                el.removeEventListener('pointerup', stop);
                el.removeEventListener('pointercancel', stop);
            };
            el.addEventListener('pointermove', move);
            el.addEventListener('pointerup', stop);
            el.addEventListener('pointercancel', stop);
            press.current = {
                ...at,
                timer: window.setTimeout(() => {
                    stop();
                    pressed.current = true;
                    if (!popup.open) openAt(at);
                }, LONG_PRESS),
            };
        },
        // A long press isn't a tap on what's under the finger.
        onClickCapture: (e: MouseEvent<HTMLElement>) => {
            onClickCapture?.(e as MouseEvent<HTMLDivElement>);
            if (!pressed.current) return;
            pressed.current = false;
            e.preventDefault();
            e.stopPropagation();
        },
    };
    // On the body: inside a transformed or glass ancestor, fixed wouldn't be the viewport.
    const anchor =
        point &&
        asked &&
        createPortal(
            <span
                aria-hidden
                {...anchorFor(popup.id)}
                style={{ ...anchorFor(popup.id).style, position: 'fixed', left: point.x, top: point.y }}
            />,
            document.body,
        );
    return (
        <>
            {asChild ? <Slot {...(props as ComponentProps<'a'>)}>{children}</Slot> : <div {...props}>{children}</div>}
            {anchor}
        </>
    );
}

/** Items of this menu, not of a submenu inside it (nor, unless it's a sheet now, a sheet's way back). */
function itemsOf(menu: HTMLElement) {
    const sheet = isSheet(menu);
    return Array.from(menu.querySelectorAll<HTMLElement>('[role^="menuitem"]')).filter(
        (item) =>
            item.closest('[role="menu"]') === menu &&
            !item.matches(':disabled, [aria-disabled="true"]') &&
            (sheet || !item.classList.contains('zen__sheet-only')),
    );
}

/** Arrow keys, Home, End and typing move between a menu's own items; a submenu's keys are its own. */
function useMenuKeys() {
    const typeahead = useTypeahead(useLocale());
    return (e: KeyboardEvent<HTMLDivElement>) => {
        const menu = e.currentTarget;
        if ((e.target as Element).closest('[role="menu"]') !== menu) return;
        const items = itemsOf(menu);
        const i = items.indexOf(document.activeElement as HTMLElement);
        const last = items.length - 1;
        const to = typeahead(
            e,
            items.map((item) => item.textContent ?? ''),
            i,
        );
        if (to !== null) {
            // A space while typing is part of the search, not a press of the item.
            e.preventDefault();
            items[to]?.focus();
            return;
        }
        // Nothing focused yet (just opened): Down starts at the top, Up at the bottom.
        const next = { ArrowDown: i + 1, ArrowUp: i === -1 ? last : i - 1, Home: 0, End: last }[e.key];
        if (next === undefined) return;
        e.preventDefault();
        items[(next + items.length) % items.length]?.focus();
    };
}

const ITEM =
    'flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-start text-sm outline-hidden select-none hover:bg-tint/[0.07] focus:bg-tint/[0.07] disabled:cursor-not-allowed disabled:opacity-50';

/**
 * One choice in a Menu: closes the menu, then runs `onSelect`. An `icon` sits
 * before the label (muted, or red with the label when `tone` is negative). With
 * `asChild`, the item's role and styles go onto your own element instead, such
 * as a router's Link.
 */
export function MenuItem({
    icon,
    tone = 'default',
    onSelect,
    asChild,
    className,
    children,
    onClick,
    ...rest
}: MenuItemProps) {
    const close = useContext(CloseContext);
    const props = {
        ...rest,
        role: 'menuitem',
        tabIndex: -1,
        className: cx(ITEM, tone === 'negative' && 'text-destructive', className),
        onClick: (e: MouseEvent<HTMLElement>) => {
            onClick?.(e as MouseEvent<HTMLButtonElement>);
            close();
            onSelect?.();
        },
    };
    const iconSlot = icon && (
        <span aria-hidden className={cx('flex shrink-0', tone !== 'negative' && 'text-muted-foreground')}>
            {icon}
        </span>
    );
    if (asChild)
        return (
            <Slot {...(props as ComponentProps<'a'>)} before={iconSlot}>
                {children}
            </Slot>
        );
    return (
        <button type="button" {...props}>
            {iconSlot}
            {children}
        </button>
    );
}

const MARK = 'flex size-4 shrink-0 items-center justify-center';

/**
 * A choice that's on or off, e.g. a column to show: choosing it flips
 * `checked` and leaves the menu open, so several can be set at once. A tick
 * shows while it's on.
 */
export function MenuCheckboxItem({
    checked: checkedProp,
    defaultChecked = false,
    onCheckedChange,
    className,
    children,
    onClick,
    ...rest
}: MenuCheckboxItemProps) {
    const [checked, setChecked] = useControllable(checkedProp, defaultChecked, onCheckedChange);
    return (
        <button
            type="button"
            {...rest}
            role="menuitemcheckbox"
            aria-checked={checked}
            tabIndex={-1}
            className={cx(ITEM, className)}
            onClick={(e) => {
                onClick?.(e);
                if (!e.defaultPrevented) setChecked(!checked);
            }}
        >
            <span aria-hidden className={MARK}>
                {checked && <CheckMicro className="size-3.5" />}
            </span>
            {children}
        </button>
    );
}

const RadioContext = createContext<{ value: string | null; select: (value: string) => void } | null>(null);

/** One choice out of several, e.g. how to sort: put MenuRadioItems inside. Choosing one leaves the menu open. */
export function MenuRadioGroup({ value: valueProp, defaultValue = null, onValueChange, ...rest }: MenuRadioGroupProps) {
    const [value, setValue] = useControllable<string | null, string>(valueProp, defaultValue, onValueChange);
    return (
        <RadioContext.Provider value={{ value, select: setValue }}>
            <div role="group" {...rest} />
        </RadioContext.Provider>
    );
}

/** One of a MenuRadioGroup's choices; a dot marks the chosen one. */
export function MenuRadioItem({ value, className, children, onClick, ...rest }: MenuRadioItemProps) {
    const group = useContext(RadioContext);
    if (!group) throw new Error('<MenuRadioItem> must be inside <MenuRadioGroup>');
    const checked = group.value === value;
    return (
        <button
            type="button"
            {...rest}
            role="menuitemradio"
            aria-checked={checked}
            tabIndex={-1}
            className={cx(ITEM, className)}
            onClick={(e) => {
                onClick?.(e);
                if (!e.defaultPrevented) group.select(value);
            }}
        >
            <span aria-hidden className={MARK}>
                {checked && <span className="size-1.5 rounded-full bg-current" />}
            </span>
            {children}
        </button>
    );
}

interface SubContextValue {
    popup: ReturnType<typeof useAnchoredPopup<HTMLDivElement>>;
    /** Its item's text, at the top of the submenu when it's a sheet. */
    label: string;
    triggerRef: RefObject<HTMLButtonElement | null>;
    triggerId: string;
    /** Opens it; from the keyboard, its first item takes focus. */
    show: (focusFirst: boolean) => void;
    /** Closes it, after a moment when the pointer may only be passing over something else on its way in. */
    hideSoon: () => void;
    stay: () => void;
}

const SubContext = createContext<SubContextValue | null>(null);

function useSub(part: string) {
    const ctx = useContext(SubContext);
    if (!ctx) throw new Error(`<${part}> must be inside <MenuSub>`);
    return ctx;
}

/** Long enough to cross another item on the way into a submenu. */
const PASSING = 250;

const shown = (el: Element | null) => {
    try {
        return !!el?.matches(':popover-open');
    } catch {
        return true; // no Popover API to ask
    }
};

/**
 * A menu inside a menu, opening beside its item: on hover, or with Enter,
 * Space or the arrow towards it; the arrow back (or Escape) closes it. Put a
 * MenuSubTrigger and a MenuSubContent inside, in a MenuContent.
 */
export function MenuSub({ onOpenChange, children }: MenuSubProps) {
    const triggerRef = useRef<HTMLButtonElement>(null);
    const triggerId = useId();
    const timer = useRef(0);
    const focusFirst = useRef(false);
    const popup = useAnchoredPopup<HTMLDivElement>({
        onOpenChange: (open) => {
            const sub = popup.popupRef.current;
            const trigger = triggerRef.current;
            if (open && focusFirst.current && sub) itemsOf(sub)[0]?.focus();
            focusFirst.current = false;
            // Back to its item, unless the whole menu closed.
            if (!open && trigger && shown(trigger.closest('[role="menu"]'))) {
                const active = document.activeElement;
                if (!active || active === document.body || sub?.contains(active)) trigger.focus();
            }
            onOpenChange?.(open);
        },
    });
    const [label, setLabel] = useState('');
    const stay = () => clearTimeout(timer.current);
    useEffect(() => stay, []);
    const value: SubContextValue = {
        popup,
        label,
        triggerRef,
        triggerId,
        show: (first) => {
            stay();
            if (popup.open) {
                if (first && popup.popupRef.current) itemsOf(popup.popupRef.current)[0]?.focus();
                return;
            }
            focusFirst.current = first;
            setLabel(triggerRef.current?.textContent?.trim() ?? '');
            popup.setOpen(true);
        },
        hideSoon: () => {
            stay();
            timer.current = window.setTimeout(() => popup.setOpen(false), PASSING);
        },
        stay,
    };
    return <SubContext.Provider value={value}>{children}</SubContext.Provider>;
}

/** Leaving for somewhere else in the menu it's in (not off the menu altogether, nor into the submenu). */
function leavingForMenu(e: PointerEvent<HTMLElement>, menu: Element | null) {
    const to = e.relatedTarget;
    return to instanceof Node && !!menu?.contains(to);
}

/** The item a submenu opens from; a chevron after its label points the way. */
export function MenuSubTrigger({
    icon,
    ref,
    className,
    children,
    onClick,
    onKeyDown,
    onPointerEnter,
    onPointerLeave,
    style,
    ...rest
}: MenuSubTriggerProps) {
    const sub = useSub('MenuSubTrigger');
    const refs = useMergedRefs(sub.triggerRef, ref);
    const { popoverTarget: _, ...wiring } = sub.popup.triggerProps;
    return (
        <button
            type="button"
            id={sub.triggerId}
            {...rest}
            ref={refs}
            {...wiring}
            role="menuitem"
            aria-haspopup="menu"
            tabIndex={-1}
            style={{ ...wiring.style, ...style }}
            className={cx(ITEM, 'data-popup-open:bg-tint/[0.07]', className)}
            // From the keyboard (no pointer: detail 0) the submenu's first item takes focus.
            onClick={(e) => {
                onClick?.(e);
                if (!e.defaultPrevented) sub.show(e.detail === 0);
            }}
            onKeyDown={(e) => {
                onKeyDown?.(e);
                if (e.defaultPrevented || isShortcut(e) || readingKey(e.key, e.currentTarget) !== 'ArrowRight') return;
                e.preventDefault();
                sub.show(true);
            }}
            // In a sheet it opens over the menu, so only when chosen.
            onPointerEnter={(e) => {
                onPointerEnter?.(e);
                if (e.pointerType !== 'touch' && !isSheet(e.currentTarget.closest('[role="menu"]'))) sub.show(false);
            }}
            onPointerLeave={(e) => {
                onPointerLeave?.(e);
                const menu = e.currentTarget.closest('[role="menu"]');
                if (leavingForMenu(e, menu) && !isSheet(menu)) sub.hideSoon();
            }}
        >
            {icon && (
                <span aria-hidden className="text-muted-foreground flex shrink-0">
                    {icon}
                </span>
            )}
            {children}
            <ChevronRightMicro aria-hidden className="text-muted-foreground ms-auto size-4 shrink-0 rtl:-scale-x-100" />
        </button>
    );
}

/** The submenu's panel, beside its item (on the other side if there's no room), its first item level with it. */
export function MenuSubContent({
    offset = 8,
    ref,
    className,
    style,
    onKeyDown,
    onPointerEnter,
    onPointerLeave,
    children,
    ...rest
}: MenuSubContentProps) {
    const sub = useSub('MenuSubContent');
    const refs = useMergedRefs(sub.popup.popupRef, ref);
    const keys = useMenuKeys();
    const sheet = useContext(SheetContext);
    const m = useMessages();
    useMenuSheetSwipe(sub.popup.popupRef, sheet && sub.popup.open);
    const back = () => {
        sub.popup.setOpen(false);
        sub.triggerRef.current?.focus();
    };
    return (
        <div
            aria-labelledby={sub.triggerId}
            {...rest}
            {...sub.popup.popupProps}
            ref={refs}
            role="menu"
            tabIndex={-1}
            data-zen-beside=""
            data-zen-sheet={sheet || undefined}
            onKeyDown={(e) => {
                onKeyDown?.(e);
                if (e.defaultPrevented) return;
                keys(e);
                if (
                    (e.target as Element).closest('[role="menu"]') === e.currentTarget &&
                    !isShortcut(e) &&
                    readingKey(e.key, e.currentTarget) === 'ArrowLeft'
                ) {
                    e.preventDefault();
                    e.stopPropagation();
                    back();
                }
            }}
            onPointerEnter={(e) => {
                onPointerEnter?.(e);
                sub.stay();
            }}
            onPointerLeave={(e) => {
                onPointerLeave?.(e);
                const parent = sub.triggerRef.current?.closest('[role="menu"]') ?? null;
                if (
                    leavingForMenu(e, parent) &&
                    !sub.triggerRef.current?.contains(e.relatedTarget as Node) &&
                    !isSheet(e.currentTarget)
                )
                    sub.hideSoon();
            }}
            // Level with its item: back up by the menu's padding.
            style={{ ...anchoredStyle(sub.popup.id, { side: 'beside', offset }), marginBlock: -6, ...style }}
            className={cx(
                'zen__popover glass glass-blur text-foreground min-w-44 rounded-xl p-1.5 outline-hidden',
                className,
            )}
        >
            {sheet && (
                <>
                    <SheetGrip />
                    {/* A finger's way back to the menu it's over (the keyboard's is the arrow back, or Escape). */}
                    <button
                        type="button"
                        role="menuitem"
                        tabIndex={-1}
                        aria-label={m.back}
                        onClick={back}
                        className={cx(ITEM, 'zen__sheet-only text-muted-foreground font-medium')}
                    >
                        <ChevronRightMicro aria-hidden className="size-4 shrink-0 -scale-x-100 rtl:scale-x-100" />
                        {sub.label}
                    </button>
                    <MenuSeparator className="zen__sheet-only" />
                </>
            )}
            {children}
        </div>
    );
}

/**
 * A row of menus, as at the top of an app (File, Edit, View): put a Menu for
 * each inside, its MenuTrigger a label. One Tab stop: ←→ move between the
 * menus, ↓ or Enter opens one; while one is open, ←→ open the one beside it
 * and pointing at another switches to it. Name it with `aria-label`.
 */
export function Menubar({ ref, className, onKeyDown, children, ...rest }: MenubarProps) {
    const own = useRef<HTMLDivElement>(null);
    const refs = useMergedRefs(own, ref);
    const [openers] = useState(() => new Map<string, (edge: 'first' | 'last') => void>());
    useRovingTabIndex(own, BAR_TRIGGER);
    return (
        <MenubarContext.Provider value={openers}>
            <div
                role="menubar"
                {...rest}
                ref={refs}
                data-zen-roving=""
                onKeyDown={(e) => {
                    onKeyDown?.(e);
                    moveFocus(e, BAR_TRIGGER);
                }}
                className={cx(
                    'zen__menubar glow-edge border-tint/10 bg-tint/[0.03] relative flex w-fit items-center gap-0.5 rounded-xl border p-1',
                    className,
                )}
            >
                {children}
            </div>
        </MenubarContext.Provider>
    );
}

const BAR_LOOK =
    'text-muted-foreground hover:text-foreground focus-ring h-8 rounded-lg px-3 text-sm transition-colors outline-hidden data-popup-open:bg-tint/[0.07] data-popup-open:text-foreground';

/** A hairline between groups of items. */
export function MenuSeparator({ className }: { className?: string }) {
    return <div role="separator" className={cx('bg-tint/[0.07] mx-2 my-1 h-px', className)} />;
}

/** Content at the top of a menu that isn't a choice, e.g. who is signed in. */
export function MenuHeader({ className, ...rest }: ComponentProps<'div'>) {
    return <div className={cx('flex items-center gap-3 px-3 py-2.5', className)} {...rest} />;
}

export interface MenuProps {
    /** Open or closed, when you keep it (with `onOpenChange` to hear the user open and close it). */
    open?: boolean;
    /** Open at first, when the menu keeps its own state. */
    defaultOpen?: boolean;
    /** Every open and close: the trigger, choosing an item, outside clicks, Escape. */
    onOpenChange?: (open: boolean) => void;
    children?: ReactNode;
}

export interface MenuSubProps {
    /** Every open and close of the submenu. */
    onOpenChange?: (open: boolean) => void;
    children?: ReactNode;
}

export interface MenuTriggerProps extends ComponentProps<'button'> {
    /** Put the trigger's props on your own button element instead of rendering one. */
    asChild?: boolean;
}

export interface MenuContextTriggerProps extends ComponentProps<'div'> {
    /** Put its props on your own element (the single child) instead of a div. */
    asChild?: boolean;
    /** Leave the browser's own context menu. */
    disabled?: boolean;
}

export interface MenuContentProps extends ComponentProps<'div'> {
    /** Which edge of the button the menu lines up with (default end; a context menu starts at the pointer), or centred on it. */
    align?: 'start' | 'end' | 'center';
    /** Gap between the button and the menu, in px. */
    offset?: number;
    /**
     * On phones (below `md`), a bottom sheet instead, as music apps show a
     * song's menu: across the bottom of the screen over a scrim, swiped down to
     * close; its submenus slide in over it, with a way back at the top.
     */
    sheet?: boolean;
}

export interface MenuItemProps extends Omit<ComponentProps<'button'>, 'onSelect'> {
    /** Shown before the label; size it yourself (e.g. size-4). */
    icon?: ReactNode;
    /** `negative` for a destructive choice: red. */
    tone?: 'default' | 'negative';
    /** Runs after the menu closes. */
    onSelect?: () => void;
    /** Put the item's role and styles on the single child element (a link) instead of a button. */
    asChild?: boolean;
}

export interface MenuCheckboxItemProps extends ComponentProps<'button'> {
    /** On (ticked); give it to control the item, or `defaultChecked` to start it. */
    checked?: boolean;
    defaultChecked?: boolean;
    onCheckedChange?: (checked: boolean) => void;
}

export interface MenuRadioGroupProps extends Omit<ComponentProps<'div'>, 'defaultValue'> {
    /** The chosen item's `value`; give it to control the group, or `defaultValue` to start it. */
    value?: string | null;
    defaultValue?: string | null;
    onValueChange?: (value: string) => void;
}

export interface MenuRadioItemProps extends Omit<ComponentProps<'button'>, 'value'> {
    value: string;
}

export interface MenuSubTriggerProps extends ComponentProps<'button'> {
    /** Shown before the label; size it yourself (e.g. size-4). */
    icon?: ReactNode;
}

export interface MenuSubContentProps extends ComponentProps<'div'> {
    /** Gap between the item and the submenu, in px (counting the menu's own padding). */
    offset?: number;
}

export type MenubarProps = ComponentProps<'div'>;
