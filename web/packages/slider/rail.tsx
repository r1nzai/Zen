import { cx } from '@zen/utils/cx';
import { reducedMotion, SPRING, springAt } from '@zen/utils/motion';
import { ComponentProps, CSSProperties, PointerEvent, useEffect, useLayoutEffect, useRef, useState } from 'react';

/*
 * What Slider, RangeSlider and SeekBar share: native range inputs that can't be seen, over a thin
 * track that grows as it's pointed at and handles that travel on Zen's spring but follow a drag
 * exactly. Their looks are in theme.css (.zen__rail). sliding.rs and Rail.kt do the same.
 */

/** Steps further apart than this (px) are glided between as a handle is dragged; it can't be under the pointer all the way. */
const STOP = 8;

const settle = `linear(${Array.from({ length: 41 }, (_, i) =>
    i === 40 ? 1 : +springAt(SPRING.stiffness, SPRING.damping, (i / 40) * (SPRING.ms / 1000)).toFixed(4),
).join(', ')})`;

/** A native range input, unseen: it takes the pointer, the keys and assistive tech, over all of its .zen__rail. Its thumb is as wide as the handle's run leaves room for. */
export function RailInput({ size, className, ...rest }: RailInputProps) {
    return (
        <input
            type="range"
            className={cx(
                'absolute inset-0 z-10 m-0 h-full w-full cursor-pointer appearance-none bg-transparent opacity-0 disabled:cursor-not-allowed',
                '[&::-moz-range-track]:h-full [&::-webkit-slider-runnable-track]:h-full',
                '[&::-moz-range-thumb]:h-5 [&::-moz-range-thumb]:border-0 [&::-webkit-slider-thumb]:h-5 [&::-webkit-slider-thumb]:appearance-none',
                size === 'sm'
                    ? '[&::-moz-range-thumb]:w-3 [&::-webkit-slider-thumb]:w-3'
                    : '[&::-moz-range-thumb]:w-5 [&::-webkit-slider-thumb]:w-5',
                className,
            )}
            {...rest}
        />
    );
}

export interface RailInputProps extends Omit<ComponentProps<'input'>, 'size' | 'type'> {
    size?: 'sm' | 'default';
}

/** Where a handle, or the fill's end, is: `at` (0 to 1) of the way along its .zen__rail-run. */
export const placed = (at: number): CSSProperties => ({ translate: distance(at) });

/** In the direction it's read; cqw is a hundredth of the run. */
const distance = (share: number) => `calc(var(--zen-dir) * ${share * 100}cqw)`;

/**
 * Shows `el` `from` (a share of the run) away from its place, to settle there on Zen's spring. Each
 * adds to those still going, so it keeps its speed, and its place can change meanwhile (a drag
 * takes over, a track plays on) without a jump.
 */
export function travel(el: Element | null, from: number) {
    run(el, { transform: `translateX(${distance(from)})` }, { transform: 'translateX(0)' });
}

/** The same for the ends of a span: how far each still has to go. */
export function travelSpan(el: Element | null, start: number, end: number) {
    run(
        el,
        { insetInlineStart: `${start * 100}%`, insetInlineEnd: `${-end * 100}%` },
        { insetInlineStart: '0%', insetInlineEnd: '0%' },
    );
}

function run(el: Element | null, from: Keyframe, to: Keyframe) {
    if (reducedMotion()) return;
    el?.animate?.([from, to], { duration: SPRING.ms, easing: settle, composite: 'add' });
}

/** Calls `move` with how far back each of `at` was, when they change; not where `follows` says a drag brought them. */
export function useTravel(at: readonly number[], follows: () => boolean, move: (from: number[]) => void) {
    const last = useRef(at);
    useLayoutEffect(() => {
        const from = at.map((v, i) => last.current[i] - v);
        last.current = at;
        if (from.some((v) => v !== 0) && !follows()) move(from);
    });
}

/**
 * The drag of a handle: `handlers` go on its RailInput. While it's held, `held` is the value it was
 * last dragged to (as `hold` was told), so that what the owner makes of it meanwhile doesn't move it.
 */
export function useDrag<T>() {
    const [held, hold] = useState<T | null>(null);
    const phase = useRef<'pressed' | 'moved' | null>(null);
    const letGo = useRef<() => void>(undefined);
    useEffect(() => () => letGo.current?.(), []);
    const handlers = {
        onPointerDown: () => {
            letGo.current?.();
            phase.current = 'pressed';
            const ends = ['pointerup', 'pointercancel'] as const;
            const over = () => {
                phase.current = null;
                // The input's own change event comes after this one, and reads its value.
                setTimeout(() => hold(null));
                letGo.current?.();
            };
            letGo.current = () => ends.forEach((end) => window.removeEventListener(end, over));
            ends.forEach((end) => window.addEventListener(end, over));
        },
        onPointerMove: (e: PointerEvent) => {
            if (phase.current && e.buttons) phase.current = 'moved';
        },
    };
    return {
        held,
        /** Says whether there's a drag to hold it. */
        hold: (value: T) => {
            if (phase.current) hold(value);
            return phase.current !== null;
        },
        handlers,
        /**
         * Whether the handle is where the pointer took it: not as the track is pressed, when it
         * travels there, nor between far apart steps (`step` is a step's share of the range).
         */
        follows: (input: HTMLElement | null, step = 0) =>
            phase.current === 'moved' && step * (input?.clientWidth ?? 0) <= STOP,
    };
}
