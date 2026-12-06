import { cx } from '@zen/utils/cx';
import { useFormReset } from '@zen/utils/form-value';
import { useControllable } from '@zen/utils/useControllable';
import { ComponentProps, CSSProperties, useEffect, useEffectEvent, useRef } from 'react';

/**
 * A range slider on the native <input type="range"> (keyboard, forms and
 * screen readers work as usual): a rounded track, filled up to the value in
 * the accent unless you give it your own `trackBackground` (e.g. a hue
 * gradient), and a glowing thumb.
 */
export default function Slider({
    value: valueProp,
    defaultValue,
    min = 0,
    max = 100,
    step = 1,
    onValueChange,
    onValueCommit,
    trackBackground,
    thumbColor,
    valueText,
    size = 'default',
    className,
    style,
    onChange,
    ...rest
}: SliderProps) {
    const [value, setValue, reset] = useControllable(valueProp, defaultValue ?? min, onValueChange);
    const ref = useRef<HTMLInputElement>(null);
    useFormReset(ref, reset);
    // The native change event fires once the user lets go (pointer up, key up).
    const commit = useEffectEvent((v: number) => onValueCommit?.(v));
    useEffect(() => {
        const input = ref.current;
        if (!input) return;
        const onChange = () => commit(Number(input.value));
        input.addEventListener('change', onChange);
        return () => input.removeEventListener('change', onChange);
    }, []);

    const pct = max > min ? ((value - min) / (max - min)) * 100 : 0;
    const track =
        trackBackground ??
        `linear-gradient(to var(--zen-end), oklch(var(--primary)) ${pct}%, oklch(var(--muted)) ${pct}%)`;

    return (
        <input
            ref={ref}
            type="range"
            min={min}
            max={max}
            step={step}
            value={value}
            aria-valuetext={valueText?.(value)}
            onChange={(e) => {
                onChange?.(e);
                setValue(Number(e.target.value));
            }}
            style={
                {
                    ...style,
                    '--zen-track': track,
                    '--zen-thumb': thumbColor ?? 'oklch(var(--primary))',
                } as CSSProperties
            }
            className={cx(
                'zen__slider h-5 w-full cursor-pointer [--zen-end:right] rtl:[--zen-end:left] appearance-none bg-transparent outline-hidden disabled:cursor-not-allowed disabled:opacity-50',
                // Track
                '[&::-webkit-slider-runnable-track]:rounded-full [&::-webkit-slider-runnable-track]:[background:var(--zen-track)]',
                '[&::-moz-range-track]:rounded-full [&::-moz-range-track]:[background:var(--zen-track)]',
                THUMB,
                SLIDER_SIZES[size],
                className,
            )}
            {...rest}
        />
    );
}

/** The glowing thumb, with its focus ring: Slider's and RangeSlider's. */
export const THUMB =
    '[&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:border-white [&::-webkit-slider-thumb]:shadow-[0_0_0_1px_oklch(0_0_0/0.3),0_0_16px_oklch(var(--glow)/calc(0.8*var(--glow-k)))] [&::-webkit-slider-thumb]:[background:var(--zen-thumb)] ' +
    '[&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-white [&::-moz-range-thumb]:shadow-[0_0_0_1px_oklch(0_0_0/0.3),0_0_16px_oklch(var(--glow)/calc(0.8*var(--glow-k)))] [&::-moz-range-thumb]:[background:var(--zen-thumb)] ' +
    'focus-visible:[&::-webkit-slider-thumb]:ring-ring/40 focus-visible:[&::-webkit-slider-thumb]:ring-4 ' +
    'focus-visible:[&::-moz-range-thumb]:ring-ring/40 focus-visible:[&::-moz-range-thumb]:ring-4';

/**
 * Track and thumb sizes; the input stays 20px tall at both, as the area to grab.
 * WebKit puts the thumb's top on the track's, so it's pulled up by half their difference.
 */
export const SLIDER_SIZES = {
    default:
        '[&::-webkit-slider-runnable-track]:h-2.5 [&::-moz-range-track]:h-2.5 ' +
        '[&::-webkit-slider-thumb]:-mt-[5px] [&::-webkit-slider-thumb]:size-5 [&::-moz-range-thumb]:size-5 ' +
        '[&::-webkit-slider-thumb]:border-2 [&::-moz-range-thumb]:border-2',
    sm:
        '[&::-webkit-slider-runnable-track]:h-1 [&::-moz-range-track]:h-1 ' +
        '[&::-webkit-slider-thumb]:-mt-1 [&::-webkit-slider-thumb]:size-3 [&::-moz-range-thumb]:size-3 ' +
        '[&::-webkit-slider-thumb]:border-[1.5px] [&::-moz-range-thumb]:border-[1.5px]',
};

export interface SliderProps extends Omit<
    ComponentProps<'input'>,
    'type' | 'value' | 'min' | 'max' | 'step' | 'defaultValue' | 'size'
> {
    /** The value, when you keep it. */
    value?: number;
    /** The first value, when the slider keeps its own (default `min`). */
    defaultValue?: number;
    min?: number;
    max?: number;
    /** `'any'` for no snapping; the arrow keys then move by the browser's own amount. */
    step?: number | 'any';
    /** While dragging (every step). */
    onValueChange?: (value: number) => void;
    /** Once the user lets go: the moment to save. */
    onValueCommit?: (value: number) => void;
    /** CSS background for the track, e.g. a gradient of hues. */
    trackBackground?: string;
    /** CSS colour for the thumb (default: the accent). */
    thumbColor?: string;
    /** Spoken value, e.g. (v) => `Hue ${v} degrees`. */
    valueText?: (value: number) => string;
    /** `'sm'`: a thin track and a small thumb, for a compact control such as a volume slider. */
    size?: 'sm' | 'default';
}
