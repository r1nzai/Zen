import { cx } from '@zen/utils/cx';
import { useGraphicsMode } from '@zen/utils/graphics';
import { Slot } from '@zen/utils/slot';
import { POPUP } from '@zen/utils/styles';
import { anchoredStyle, anchorFor, useAnchorFallback } from '@zen/utils/useAnchoredPopup';
import {
    Children,
    ComponentProps,
    createContext,
    FocusEvent,
    PointerEvent,
    ReactNode,
    useContext,
    useEffect,
    useId,
    useRef,
    useState,
} from 'react';

import { focusIn, focusOut, panelIn, panelOut, pointIn, pointOut, setDelay, type Tip, watch } from './shared';

const TooltipContext = createContext<Tip | null>(null);

function useTooltip(part: string) {
    const ctx = useContext(TooltipContext);
    if (!ctx) throw new Error(`<${part}> must be inside <Tooltip>`);
    return ctx;
}

/**
 * A short hint, shown once the pointer rests on its trigger (`openDelay`), or at
 * once when the trigger gets keyboard focus. The page shows one at a time: from
 * trigger to trigger it moves on, with no second wait and nothing to wrap them in.
 * A click, Escape or scrolling closes it. The trigger is described by it for
 * screen readers. Put a TooltipTrigger and a TooltipContent inside. For anything
 * to click or fill in, use Popover.
 */
export default function Tooltip({ openDelay = 400, children }: TooltipProps) {
    useGraphicsMode();
    const id = `zen__tooltip-${useId().replace(/[^\w-]/g, '')}`;
    const [tip] = useState<Tip>(() => ({ id, delay: openDelay, trigger: null }));
    useEffect(() => setDelay(tip, openDelay), [tip, openDelay]);
    return <TooltipContext.Provider value={tip}>{children}</TooltipContext.Provider>;
}

/** What the tooltip describes: a button by default. With `asChild`, your own focusable element instead. */
export function TooltipTrigger({
    asChild,
    style,
    onPointerEnter,
    onPointerLeave,
    onFocus,
    onBlur,
    children,
    ...rest
}: TooltipTriggerProps) {
    const tip = useTooltip('TooltipTrigger');
    useEffect(() => watch(tip), [tip]);
    const props = {
        'aria-describedby': tip.id,
        ...rest,
        ...anchorFor(tip.id),
        style: { ...anchorFor(tip.id).style, ...style },
        onPointerEnter: (e: PointerEvent<HTMLButtonElement>) => {
            onPointerEnter?.(e);
            if (e.pointerType === 'mouse') pointIn(tip, e);
        },
        onPointerLeave: (e: PointerEvent<HTMLButtonElement>) => {
            onPointerLeave?.(e);
            pointOut(tip);
        },
        onFocus: (e: FocusEvent<HTMLButtonElement>) => {
            onFocus?.(e);
            focusIn(tip, e.currentTarget);
        },
        onBlur: (e: FocusEvent<HTMLButtonElement>) => {
            onBlur?.(e);
            focusOut(tip, e.currentTarget, e.relatedTarget);
        },
    };
    if (asChild) return <Slot {...(props as unknown as ComponentProps<'a'>)}>{children}</Slot>;
    return (
        <button type="button" {...props}>
            {children}
        </button>
    );
}

/**
 * The hint: glass, below the trigger (above it if there's no room), centred on
 * it by default. `side="beside"` puts it after the trigger instead (before it
 * if there's no room), as for the icons of a collapsed sidebar.
 */
export function TooltipContent({
    side = 'below',
    align = 'center',
    offset = 5,
    className,
    style,
    onPointerEnter,
    onPointerLeave,
    children,
    ...rest
}: TooltipContentProps) {
    const tip = useTooltip('TooltipContent');
    const ref = useRef<HTMLDivElement>(null);
    // Moving on, what's in it slides as one: words need an element to do that by.
    const words = Children.toArray(children).some((child) => typeof child !== 'object');
    useAnchorFallback(ref);
    return (
        <div
            {...rest}
            ref={ref}
            id={tip.id}
            role="tooltip"
            // Manual: it doesn't close other popovers, and the trigger decides when it shows.
            popover="manual"
            onPointerEnter={(e) => {
                onPointerEnter?.(e);
                panelIn(tip);
            }}
            onPointerLeave={(e) => {
                onPointerLeave?.(e);
                panelOut(tip);
            }}
            // Beside, the gap is across (theme.css), and it slides out sideways.
            data-zen-beside={side === 'beside' ? '' : undefined}
            style={{
                ...anchoredStyle(tip.id, { side, align, offset, edge: 8 }),
                ...(side === 'beside' && { marginBlock: 0 }),
                ...style,
            }}
            className={cx(
                'zen__popover fixed z-50 w-max max-w-[min(20rem,calc(100vw-1rem))] overflow-visible px-2.5 py-1.5 text-xs',
                POPUP,
                className,
            )}
        >
            {words ? <div>{children}</div> : children}
        </div>
    );
}

export interface TooltipProps {
    /** How long the pointer rests on the trigger before it opens, in ms. Coming from another tooltip it opens at once. */
    openDelay?: number;
    children?: ReactNode;
}

export interface TooltipTriggerProps extends ComponentProps<'button'> {
    /** Put the trigger's props on your own focusable element instead of rendering a button. */
    asChild?: boolean;
}

export interface TooltipContentProps extends ComponentProps<'div'> {
    /** Below the trigger (default; above if there's no room), or beside it (after it; before if there's no room). */
    side?: 'below' | 'beside';
    /** Centred on the trigger (default), or lined up with its start or end edge (beside: its top or bottom). */
    align?: 'start' | 'end' | 'center';
    /** Gap from the trigger, in px. */
    offset?: number;
}
