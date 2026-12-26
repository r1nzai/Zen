import { cx } from '@zen/utils/cx';
import { useFormReset } from '@zen/utils/form-value';
import { useMergedRefs } from '@zen/utils/refs';
import { useControllable } from '@zen/utils/useControllable';
import { ComponentProps, CSSProperties, useEffect, useEffectEvent, useRef } from 'react';

import { placed, RailInput, travel, useDrag, useTravel } from './rail';

/**
 * A range slider on the native <input type="range"> (keyboard, forms and
 * screen readers work as usual): a thin track, filled up to the value in the
 * accent unless you give it your own `trackBackground` (e.g. a hue gradient),
 * and a glowing handle. Pointed at, the track grows. The handle follows a drag
 * exactly, and travels to a value it's sent to any other way. `className` and
 * `style` go on the box; the rest (an id, aria-*, data-*, a ref) on the input.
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
    ref,
    onChange,
    onPointerDown,
    onPointerMove,
    ...rest
}: SliderProps) {
    const [value, setValue, reset] = useControllable(valueProp, defaultValue ?? min, onValueChange);
    const input = useRef<HTMLInputElement>(null);
    useFormReset(input, reset);
    // The native change event fires once the user lets go (pointer up, key up).
    const commit = useEffectEvent((v: number) => onValueCommit?.(v));
    useEffect(() => {
        const el = input.current;
        if (!el) return;
        const onChange = () => commit(Number(el.value));
        el.addEventListener('change', onChange);
        return () => el.removeEventListener('change', onChange);
    }, []);

    const drag = useDrag<number>();
    const range = max - min;
    const at = range > 0 ? Math.min(Math.max(((drag.held ?? value) - min) / range, 0), 1) : 0;
    const fill = useRef<HTMLSpanElement>(null);
    const handle = useRef<HTMLSpanElement>(null);
    useTravel(
        [at],
        () => drag.follows(input.current, step === 'any' ? 0 : step / range),
        ([from]) => [fill, handle].forEach((part) => travel(part.current, from)),
    );

    return (
        <span
            data-size={size}
            className={cx('zen__slider zen__rail relative inline-block h-5 w-full has-disabled:opacity-50', className)}
            style={
                {
                    ...style,
                    '--zen-track': trackBackground,
                    '--zen-thumb': thumbColor,
                } as CSSProperties
            }
        >
            <span aria-hidden className="zen__rail-track">
                {!trackBackground && (
                    <span className="zen__rail-run">
                        <span ref={fill} className="zen__rail-fill" style={placed(at)} />
                    </span>
                )}
            </span>
            <span aria-hidden className="zen__rail-run">
                <span ref={handle} className="zen__rail-handle" style={placed(at)} />
            </span>
            <RailInput
                ref={useMergedRefs(input, ref)}
                size={size}
                min={min}
                max={max}
                step={step}
                value={value}
                aria-valuetext={valueText?.(value)}
                onChange={(e) => {
                    onChange?.(e);
                    const v = Number(e.target.value);
                    drag.hold(v);
                    setValue(v);
                }}
                onPointerDown={(e) => {
                    onPointerDown?.(e);
                    drag.handlers.onPointerDown();
                }}
                onPointerMove={(e) => {
                    onPointerMove?.(e);
                    drag.handlers.onPointerMove(e);
                }}
                {...rest}
            />
        </span>
    );
}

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
    /** CSS colour for the handle (default: the accent). */
    thumbColor?: string;
    /** Spoken value, e.g. (v) => `Hue ${v} degrees`. */
    valueText?: (value: number) => string;
    /** `'sm'`: a thinner track and a smaller handle, for a compact control such as a volume slider. */
    size?: 'sm' | 'default';
}
