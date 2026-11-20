import { RefCallback, useCallback, useMemo, useRef, useState } from 'react';

export interface MediaState {
    /** Playing, or about to (not paused). */
    playing: boolean;
    /** Playing but stalled, waiting for data. */
    waiting: boolean;
    ended: boolean;
    /** Seconds in. */
    currentTime: number;
    /** Seconds long; 0 until known, and for a live stream. */
    duration: number;
    /** Seconds loaded from the start of the stretch being played: how far it can play without waiting. */
    buffered: number;
    /** 0 to 1. */
    volume: number;
    muted: boolean;
    playbackRate: number;
    /** Why the source can't play, if it can't. */
    error: MediaError | null;
    /** The browser wouldn't start playing without a tap first (autoplay): play again from a press. Until it plays. */
    blocked: boolean;
}

export interface MediaPlayer extends MediaState {
    /** Settles once playing starts or doesn't; never rejects: see `blocked` and `error` for why it didn't. */
    play: () => Promise<void>;
    pause: () => void;
    toggle: () => Promise<void>;
    /** Jump to a time, in seconds. */
    seek: (time: number) => void;
    setVolume: (volume: number) => void;
    setMuted: (muted: boolean) => void;
}

const EVENTS = [
    'play',
    'pause',
    'playing',
    'waiting',
    'ended',
    'timeupdate',
    'durationchange',
    'loadedmetadata',
    'progress',
    'seeking',
    'volumechange',
    'ratechange',
    'emptied',
    'error',
] as const;

/** What the element says; `blocked` is the player's own. */
type ElementState = Omit<MediaState, 'blocked'>;

const INITIAL: ElementState = {
    playing: false,
    waiting: false,
    ended: false,
    currentTime: 0,
    duration: 0,
    buffered: 0,
    volume: 1,
    muted: false,
    playbackRate: 1,
    error: null,
};

function read(el: HTMLMediaElement): ElementState {
    const time = el.currentTime;
    let buffered = 0;
    for (let i = 0; i < el.buffered.length; i++) {
        if (el.buffered.start(i) <= time && time <= el.buffered.end(i)) buffered = el.buffered.end(i);
    }
    return {
        playing: !el.paused,
        waiting: !el.paused && el.readyState < HTMLMediaElement.HAVE_FUTURE_DATA,
        ended: el.ended,
        currentTime: time,
        duration: Number.isFinite(el.duration) ? el.duration : 0,
        buffered,
        volume: el.volume,
        muted: el.muted,
        playbackRate: el.playbackRate,
        error: el.error,
    };
}

const same = (a: ElementState, b: ElementState) =>
    (Object.keys(a) as (keyof ElementState)[]).every((key) => Object.is(a[key], b[key]));

/**
 * Plays audio or video through your own <audio> or <video> element, and keeps
 * its state for the UI: playing, time, duration, buffered, volume. Returns the
 * ref for the element, kept apart from the player so reading the player isn't
 * reading a ref: `const [ref, player] = useMediaPlayer(); <audio ref={ref} />`.
 * Pair it with SeekBar, and with useMediaSession for the lock screen and media keys.
 */
export function useMediaPlayer(): [ref: RefCallback<HTMLMediaElement>, player: MediaPlayer] {
    const [state, setState] = useState(INITIAL);
    const [blocked, setBlocked] = useState(false);
    const element = useRef<HTMLMediaElement | null>(null);

    const ref = useCallback<RefCallback<HTMLMediaElement>>((el) => {
        if (!el) return;
        element.current = el;
        const update = () => {
            setState((prev) => (same(prev, read(el)) ? prev : read(el)));
            if (!el.paused) setBlocked(false);
        };
        update();
        for (const type of EVENTS) el.addEventListener(type, update);
        return () => {
            for (const type of EVENTS) el.removeEventListener(type, update);
            if (element.current === el) element.current = null;
        };
    }, []);

    const controls = useMemo(() => {
        const play = async () => {
            const el = element.current;
            if (!el) return;
            try {
                await el.play();
                setBlocked(false);
            } catch (error) {
                // The browser wants a tap first. Otherwise a pause() interrupted it (AbortError), which is the
                // pause working, or the source can't play (NotSupportedError), which the element's error says.
                setBlocked(error instanceof DOMException && error.name === 'NotAllowedError');
            }
        };
        const pause = () => element.current?.pause();
        return {
            play,
            pause,
            toggle: () => (element.current?.paused === false ? Promise.resolve(pause()) : play()),
            seek: (time: number) => {
                const el = element.current;
                if (!el) return;
                const end = Number.isFinite(el.duration) ? el.duration : Infinity;
                el.currentTime = Math.min(Math.max(time, 0), end);
            },
            setVolume: (volume: number) => {
                if (element.current) element.current.volume = Math.min(Math.max(volume, 0), 1);
            },
            setMuted: (muted: boolean) => {
                if (element.current) element.current.muted = muted;
            },
        };
    }, []);

    return [ref, { ...state, blocked, ...controls }];
}
