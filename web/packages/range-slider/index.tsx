import { useMessages } from '@zen/locale-provider';
import { SLIDER_SIZES, THUMB } from '@zen/slider';
import { cx } from '@zen/utils/cx';
import { useFormReset } from '@zen/utils/form-value';
import { useControllable } from '@zen/utils/useControllable';
import { ComponentProps, CSSProperties, useRef } from 'react';

/**
 * Two thumbs on one track, for a span such as an amount from $50 to $500:
 * two native range inputs (keyboard, forms and screen readers work as on
 * Slider), the span between them filled. The thumbs can meet but not cross;
 * once met, a drag moves the low one left and the high one right.
 */
export default function RangeSlider({
    value: valueProp,
    defaultValue,
    min = 0,
    max = 100,
    step = 1,
    onValueChange,
    onValueCommit,
    label,
    thumbLabels: thumbLabelsProp,
    valueText,
    size = 'default',
    name,
    disabled,
    className,
    style,
    ...rest
}: RangeSliderProps) {
    const m = useMessages();
    const thumbLabels = thumbLabelsProp ?? [m.minimum, m.maximum];
    const [[low, high], setValue, reset] = useControllable<readonly [number, number], [number, number]>(
        valueProp,
        defaultValue ?? [min, max],
        onValueChange,
    );
    const lowInput = useRef<HTMLInputElement>(null);
    const highInput = useRef<HTMLInputElement>(null);
    useFormReset(lowInput, reset);
    // The press or key under way: the span when it began (to commit only a change) and, for a
    // drag of thumbs that had met, the thumb it moves (null until it goes one way).
    const gesture = useRef<{ from: readonly [number, number]; thumb?: 0 | 1 | null } | null>(null);
    const end = () => {
        const drag = gesture.current;
        gesture.current = null;
        if (!drag) return;
        // Focus goes to the thumb that moved once let go: Firefox drops a drag whose input loses focus.
        if (drag.thumb != null) (drag.thumb === 0 ? lowInput : highInput).current?.focus();
        if (drag.from[0] !== low || drag.from[1] !== high) onValueCommit?.([low, high]);
    };
    const at = (v: number) => (max > min ? ((v - min) / (max - min)) * 100 : 0);
    return (
        <div
            role="group"
            aria-label={label}
            {...rest}
            className={cx('zen__range-slider relative h-5 w-full', disabled && 'opacity-50', className)}
            style={{ '--zen-thumb': 'oklch(var(--primary))', ...style } as CSSProperties}
        >
            <div
                aria-hidden
                className={cx(
                    'absolute inset-x-0 top-1/2 -translate-y-1/2 rounded-full [--zen-end:right] rtl:[--zen-end:left]',
                    size === 'sm' ? 'h-1' : 'h-2.5',
                )}
                style={{
                    background: `linear-gradient(to var(--zen-end), oklch(var(--muted)) ${at(low)}%, oklch(var(--primary)) ${at(low)}% ${at(high)}%, oklch(var(--muted)) ${at(high)}%)`,
                }}
            />
            {([low, high] as const).map((value, i) => (
                <input
                    key={i}
                    ref={i === 0 ? lowInput : highInput}
                    type="range"
                    name={name}
                    min={min}
                    max={max}
                    step={step}
                    value={value}
                    disabled={disabled}
                    aria-label={thumbLabels[i]}
                    aria-valuetext={valueText?.(value)}
                    onChange={(e) => {
                        const v = Number(e.target.value);
                        const drag = gesture.current;
                        if (drag?.thumb === null) {
                            if (v === low) return;
                            drag.thumb = v < low ? 0 : 1;
                        }
                        const next: [number, number] =
                            (drag?.thumb ?? i) === 0 ? [Math.min(v, high), high] : [low, Math.max(v, low)];
                        if (next[0] !== low || next[1] !== high) setValue(next);
                    }}
                    onPointerDown={() => {
                        gesture.current = low === high ? { from: [low, high], thumb: null } : { from: [low, high] };
                    }}
                    onKeyDown={(e) => {
                        if (!e.repeat) gesture.current = { from: [low, high] };
                    }}
                    onPointerUp={end}
                    onPointerCancel={end}
                    onKeyUp={end}
                    // Thumbs that overlap: the one with more of the track to move into goes on top.
                    style={{ zIndex: i === 0 && low > (min + max) / 2 ? 2 : 1 }}
                    className={cx(
                        'pointer-events-none absolute inset-0 h-5 w-full cursor-pointer appearance-none bg-transparent outline-hidden disabled:cursor-not-allowed',
                        '[&::-moz-range-track]:bg-transparent',
                        '[&::-webkit-slider-thumb]:pointer-events-auto [&::-moz-range-thumb]:pointer-events-auto',
                        THUMB,
                        SLIDER_SIZES[size],
                    )}
                />
            ))}
        </div>
    );
}

/** Other props (aria-*, data-*, an id) go on the group around the thumbs. */
export interface RangeSliderProps extends Omit<ComponentProps<'div'>, 'defaultValue' | 'children'> {
    /** The span, low then high, when you keep it. */
    value?: readonly [number, number];
    /** The first span, when the slider keeps its own (default the whole range). */
    defaultValue?: readonly [number, number];
    /** Form field name: low and high are submitted under it, in that order. */
    name?: string;
    min?: number;
    max?: number;
    step?: number;
    /** While dragging (every step). */
    onValueChange?: (value: [number, number]) => void;
    /** Once the user lets go: the moment to save or filter. */
    onValueCommit?: (value: [number, number]) => void;
    /** Accessible name of the pair, e.g. "Amount". */
    label: string;
    /** Each thumb's name (default "Minimum", "Maximum"). */
    thumbLabels?: readonly [string, string];
    /** Spoken value of a thumb, e.g. (v) => `$${v}`. */
    valueText?: (value: number) => string;
    /** `'sm'`: a thin track and small thumbs, as on Slider. */
    size?: 'sm' | 'default';
    disabled?: boolean;
    className?: string;
}
