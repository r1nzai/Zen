import { useMessages } from '@zen/locale-provider';
import { SliderProps } from '@zen/slider';
import { placed, RailInput, travel, useDrag } from '@zen/slider/rail';
import { cx } from '@zen/utils/cx';
import { formatDuration } from '@zen/utils/duration';
import { isShortcut } from '@zen/utils/keys';
import { useMergedRefs } from '@zen/utils/refs';
import {
    CSSProperties,
    KeyboardEvent,
    PointerEvent,
    useEffect,
    useEffectEvent,
    useLayoutEffect,
    useRef,
    useState,
} from 'react';

// Seconds an arrow key moves, as video players do.
const KEY_STEP = 5;
/** How far in from the bar's ends (px) the handle's centre turns. */
const ENDS = 10;

/**
 * Where playback is in a track, and the way to move it: filled up to the
 * current time, shaded on to what's loaded, between the time played and the
 * length. While playing it glides, run by the browser's compositor between
 * the player's time updates. It's a thin line until it's pointed at, when its
 * handle shows and a bubble says the time under the pointer. While dragging,
 * the time follows the handle and the track keeps playing; letting go seeks.
 * The arrow keys seek 5 seconds.
 */
export default function SeekBar({
    currentTime,
    duration,
    buffered = 0,
    playing = false,
    playbackRate = 1,
    onSeek,
    times = 'beside',
    bubble = true,
    disabled,
    thumbColor,
    valueText,
    className,
    style,
    ref,
    onKeyDown,
    onChange,
    onPointerDown,
    onPointerMove,
    ...rest
}: SeekBarProps) {
    const m = useMessages();
    const drag = useDrag<number>();
    // Moved some other way than by a drag (by assistive tech), till it's committed.
    const [moved, setMoved] = useState<number | null>(null);
    const dragging = drag.held ?? moved;
    // Once let go, the handle stays where it was dropped until the player reports the seek.
    const [dropped, setDropped] = useState<{ at: number; from: number } | null>(null);
    const settling = dropped && dropped.from === currentTime ? dropped.at : null;
    const time = Math.max(0, Math.min(dragging ?? settling ?? currentTime, duration));
    // Where the pointer is along the handle's run, 0 to 1.
    const [pointed, setPointed] = useState(0);
    const input = useRef<HTMLInputElement>(null);
    const fill = useRef<HTMLSpanElement>(null);
    const handle = useRef<HTMLSpanElement>(null);

    const seek = (to: number) => {
        setDropped({ at: to, from: currentTime });
        onSeek(to);
    };
    const commit = useEffectEvent((to: number) => {
        setMoved(null);
        seek(to);
    });
    useEffect(() => {
        const el = input.current;
        if (!el) return;
        const onChange = () => commit(Number(el.value));
        el.addEventListener('change', onChange);
        return () => el.removeEventListener('change', onChange);
    }, []);

    // The fill and handle are placed at the time, then (while playing) slide on
    // to the end at the track's speed: a linear animation run by the browser,
    // so nothing happens per frame. A time update that agrees with the slide
    // leaves it be; one that doesn't (a seek, a stall) starts it again from
    // there, and they travel over the difference. Another length is another
    // track: they start in its place.
    const gliding = playing && dragging === null && settling === null && duration > 0 && time < duration;
    const glide = useRef<{ animations: Animation[]; from: number; rate: number } | null>(null);
    const last = useRef({ time, duration });
    useLayoutEffect(() => {
        const parts = [fill.current, handle.current].filter((el) => el !== null);
        const running = glide.current;
        const elapsed = Number(running?.animations[0]?.currentTime ?? 0) / 1000;
        const was = running ? running.from + elapsed * running.rate : last.current.time;
        const same = last.current.duration === duration;
        last.current = { time, duration };
        if (gliding && same && running?.rate === playbackRate && Math.abs(was - time) < 0.15) return;
        running?.animations.forEach((animation) => animation.cancel());
        glide.current = null;
        if (same && duration > 0 && was !== time && !drag.follows(input.current))
            for (const el of parts) travel(el, (was - time) / duration);
        if (!gliding) return;
        const animations = parts.map((el) =>
            el.animate([placed(time / duration) as Keyframe, placed(1) as Keyframe], {
                duration: ((duration - time) / playbackRate) * 1000,
                easing: 'linear',
                fill: 'forwards',
            }),
        );
        glide.current = { animations, from: time, rate: playbackRate };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [time, duration, gliding, playbackRate]);
    useLayoutEffect(
        () => () => {
            glide.current?.animations.forEach((animation) => animation.cancel());
            glide.current = null;
        },
        [],
    );

    const point = (e: PointerEvent<HTMLInputElement>) => {
        const box = e.currentTarget.getBoundingClientRect();
        const along = (e.clientX - box.left - ENDS) / (box.width - 2 * ENDS);
        const rtl = getComputedStyle(e.currentTarget).direction === 'rtl';
        setPointed(Math.min(Math.max(rtl ? 1 - along : along, 0), 1));
    };
    const keys = (e: KeyboardEvent<HTMLInputElement>) => {
        onKeyDown?.(e);
        if (e.defaultPrevented || isShortcut(e)) return;
        const rtl = getComputedStyle(e.currentTarget).direction === 'rtl';
        const by = { ArrowUp: 1, ArrowDown: -1, ArrowRight: rtl ? -1 : 1, ArrowLeft: rtl ? 1 : -1 }[e.key];
        if (!by) return;
        e.preventDefault();
        seek(Math.max(0, Math.min(time + by * KEY_STEP, duration)));
    };
    const off = disabled || duration <= 0;
    const share = (t: number) => (duration > 0 ? Math.min(t, duration) / duration : 0);
    const below = times === 'below';
    // Beside it, both times are as wide as the length, so the track doesn't shift as they count.
    const chars = formatDuration(duration).length;
    const width = below ? undefined : { width: `${chars}ch` };
    return (
        <div
            data-times={times}
            className={cx(
                'zen__seek-bar flex items-center',
                below ? 'flex-wrap justify-between gap-y-1' : 'gap-3',
                className,
            )}
            style={style}
        >
            <span
                className={cx('text-muted-foreground shrink-0 text-xs tabular-nums', !below && 'text-end')}
                style={width}
            >
                {formatDuration(time)}
            </span>
            <div
                data-bare
                className={cx(
                    'group/seek zen__rail relative h-5 min-w-0 flex-1 has-disabled:opacity-50',
                    below && 'order-first basis-full',
                )}
                style={{ '--zen-thumb': thumbColor, '--zen-pointed': pointed } as CSSProperties}
            >
                <span aria-hidden className="zen__rail-track">
                    <span className="zen__rail-loaded" style={{ width: `${share(buffered) * 100}%` }} />
                    <span className="zen__rail-ahead" />
                    <span className="zen__rail-run">
                        <span ref={fill} className="zen__rail-fill" style={placed(share(time))} />
                    </span>
                </span>
                <span aria-hidden className="zen__rail-run">
                    <span ref={handle} className="zen__rail-handle" style={placed(share(time))} />
                </span>
                {bubble && !off && (
                    <span
                        aria-hidden
                        data-time={formatDuration(dragging ?? pointed * duration)}
                        // Solid: in a glass bar, its blur would see only the bar.
                        className="zen__rail-bubble glass text-foreground bg-card! rounded-xl px-2 py-[3px] text-xs tabular-nums [--glass-shadow:var(--popup-shadow)]"
                        style={
                            {
                                '--zen-chars': chars,
                                ...(dragging !== null && { '--zen-pointed': share(time) }),
                            } as CSSProperties
                        }
                    />
                )}
                <RailInput
                    ref={useMergedRefs(input, ref)}
                    aria-label={m.seek}
                    aria-valuetext={valueText?.(time) ?? m.timeOf(formatDuration(time), formatDuration(duration))}
                    min={0}
                    max={duration || 1}
                    step="any"
                    value={time}
                    disabled={off}
                    onKeyDown={keys}
                    onChange={(e) => {
                        onChange?.(e);
                        const to = Number(e.target.value);
                        if (!drag.hold(to)) setMoved(to);
                    }}
                    onPointerDown={(e) => {
                        onPointerDown?.(e);
                        point(e);
                        drag.handlers.onPointerDown();
                    }}
                    onPointerMove={(e) => {
                        onPointerMove?.(e);
                        point(e);
                        drag.handlers.onPointerMove(e);
                    }}
                    {...rest}
                />
            </div>
            <span className="text-muted-foreground shrink-0 text-xs tabular-nums" style={width}>
                {formatDuration(duration)}
            </span>
        </div>
    );
}

export interface SeekBarProps extends Omit<
    SliderProps,
    'value' | 'defaultValue' | 'min' | 'max' | 'step' | 'onValueChange' | 'onValueCommit' | 'trackBackground' | 'size'
> {
    /** Seconds played. */
    currentTime: number;
    /** Seconds long; 0 while unknown (the bar is disabled). */
    duration: number;
    /** Seconds loaded, shaded on the track past the time played. */
    buffered?: number;
    /** While the time is running (playing, not waiting for data): the bar glides on between time updates. */
    playing?: boolean;
    /** How fast it moves on while playing (default 1). */
    playbackRate?: number;
    /** When the user lets go, or steps with the keys: the time to play from. */
    onSeek: (time: number) => void;
    /** Where the time played and the length go: either side of the bar (default), or under its ends, as on a phone's Now Playing screen. */
    times?: 'beside' | 'below';
    /** Whether the time under the pointer shows over the bar, or where a drag would land (default true). */
    bubble?: boolean;
}
