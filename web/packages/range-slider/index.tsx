import { useMessages } from '@zen/locale-provider';
import { placed, RailInput, travel, travelSpan, useDrag, useTravel } from '@zen/slider/rail';
import { cx } from '@zen/utils/cx';
import { useFormReset } from '@zen/utils/form-value';
import { useControllable } from '@zen/utils/useControllable';
import { ComponentProps, useRef, useState } from 'react';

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
    const [pressed, setPressed] = useState<0 | 1 | null>(null);
    const end = () => {
        const drag = gesture.current;
        gesture.current = null;
        setPressed(null);
        if (!drag) return;
        // Focus goes to the thumb that moved once let go: Firefox drops a drag whose input loses focus.
        if (drag.thumb != null) (drag.thumb === 0 ? lowInput : highInput).current?.focus();
        if (drag.from[0] !== low || drag.from[1] !== high) onValueCommit?.([low, high]);
    };
    const drag = useDrag<readonly [number, number]>();
    const range = max - min;
    const shown = drag.held ?? [low, high];
    const at = shown.map((v) => (range > 0 ? Math.min(Math.max((v - min) / range, 0), 1) : 0));
    const span = useRef<HTMLSpanElement>(null);
    const handles = useRef<HTMLSpanElement>(null);
    useTravel(
        at,
        () => drag.follows(lowInput.current, step / range),
        (from) => {
            travelSpan(span.current, from[0], from[1]);
            from.forEach((far, i) => far && travel(handles.current?.children[i] ?? null, far));
        },
    );
    // Thumbs that overlap: the one with more of the track to move into goes on top.
    const lowOnTop = shown[0] > (min + max) / 2;
    return (
        <div
            role="group"
            aria-label={label}
            {...rest}
            data-size={size}
            className={cx('zen__range-slider zen__rail relative h-5 w-full has-disabled:opacity-50', className)}
        >
            <span aria-hidden className="zen__rail-track">
                <span className="zen__rail-run">
                    <span
                        ref={span}
                        className="zen__rail-span"
                        style={{ insetInlineStart: `${at[0] * 100}%`, insetInlineEnd: `${(1 - at[1]) * 100}%` }}
                    />
                </span>
            </span>
            <span ref={handles} aria-hidden className="zen__rail-run">
                {at.map((share, i) => (
                    <span
                        key={i}
                        data-held={pressed === i || undefined}
                        className="zen__rail-handle"
                        style={{ ...placed(share), zIndex: i === 0 && lowOnTop ? 2 : 1 }}
                    />
                ))}
            </span>
            {([low, high] as const).map((value, i) => (
                <RailInput
                    key={i}
                    ref={i === 0 ? lowInput : highInput}
                    size={size}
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
                        const moving = gesture.current;
                        if (moving?.thumb === null) {
                            if (v === low) return;
                            moving.thumb = v < low ? 0 : 1;
                            setPressed(moving.thumb);
                        }
                        const next: [number, number] =
                            (moving?.thumb ?? i) === 0 ? [Math.min(v, high), high] : [low, Math.max(v, low)];
                        if (next[0] === low && next[1] === high) return;
                        drag.hold(next);
                        setValue(next);
                    }}
                    onPointerDown={() => {
                        gesture.current = low === high ? { from: [low, high], thumb: null } : { from: [low, high] };
                        setPressed(i as 0 | 1);
                        drag.handlers.onPointerDown();
                    }}
                    onPointerMove={drag.handlers.onPointerMove}
                    onKeyDown={(e) => {
                        if (!e.repeat) gesture.current = { from: [low, high] };
                    }}
                    onPointerUp={end}
                    onPointerCancel={end}
                    onKeyUp={end}
                    // Only the thumbs take the pointer, the one on top first.
                    style={{ zIndex: i === 0 && lowOnTop ? 12 : 11 }}
                    className="pointer-events-none [&::-moz-range-thumb]:pointer-events-auto [&::-webkit-slider-thumb]:pointer-events-auto"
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
    /** `'sm'`: a thinner track and smaller handles, as on Slider. */
    size?: 'sm' | 'default';
    disabled?: boolean;
    className?: string;
}
