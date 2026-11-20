import { type RefObject, useEffect, useLayoutEffect, useRef } from 'react';

import type { MediaPlayer } from './useMediaPlayer';

export interface MediaSessionOptions {
    title?: string;
    artist?: string;
    album?: string;
    /** Cover art, e.g. `[{ src: '/cover-512.jpg', sizes: '512x512', type: 'image/jpeg' }]`. */
    artwork?: MediaImage[];
    /** Shows a previous button on the lock screen and makes the key work. */
    onPrevious?: () => void;
    /** Shows a next button on the lock screen and makes the key work. */
    onNext?: () => void;
    /** Seconds the skip back and forward buttons move (default 10). */
    seekOffset?: number;
}

/** What useMediaSession needs from a player: useMediaPlayer's, or your own. */
export type MediaSessionPlayer = Pick<
    MediaPlayer,
    'playing' | 'currentTime' | 'duration' | 'playbackRate' | 'play' | 'pause' | 'seek'
>;

interface Shown {
    player: MediaSessionPlayer;
    options: MediaSessionOptions;
}

// The page has one session: the hook that came last shows on it, and when it goes the one before shows again.
const owners: RefObject<Shown>[] = [];
const showing = (owner: RefObject<Shown>) => owners.at(-1) === owner;

const ACTIONS: MediaSessionAction[] = [
    'play',
    'pause',
    'seekto',
    'seekbackward',
    'seekforward',
    'previoustrack',
    'nexttrack',
];

function setHandler(action: MediaSessionAction, handler: MediaSessionActionHandler | null) {
    try {
        navigator.mediaSession.setActionHandler(action, handler);
    } catch {
        // An action this browser doesn't know.
    }
}

function showMetadata({ options: { title, artist, album, artwork } }: Shown) {
    navigator.mediaSession.metadata = new MediaMetadata({ title, artist, album, artwork });
}

function showState({ player }: Shown) {
    navigator.mediaSession.playbackState = player.playing ? 'playing' : 'paused';
}

function showPosition({ player: { duration, currentTime, playbackRate } }: Shown) {
    try {
        if (duration > 0)
            navigator.mediaSession.setPositionState({
                duration,
                position: Math.min(currentTime, duration),
                playbackRate: playbackRate || 1,
            });
        else navigator.mediaSession.setPositionState();
    } catch {
        // Browsers that can't show a position.
    }
}

function showHandlers(owner: RefObject<Shown>) {
    const offset = () => owner.current.options.seekOffset ?? 10;
    const now = () => owner.current.player;
    const { onPrevious, onNext } = owner.current.options;
    const handlers: [MediaSessionAction, MediaSessionActionHandler | null][] = [
        ['play', () => void now().play()],
        ['pause', () => now().pause()],
        ['seekto', (d) => d.seekTime != null && now().seek(d.seekTime)],
        ['seekbackward', (d) => now().seek(now().currentTime - (d.seekOffset ?? offset()))],
        ['seekforward', (d) => now().seek(now().currentTime + (d.seekOffset ?? offset()))],
        ['previoustrack', onPrevious ? () => owner.current.options.onPrevious?.() : null],
        ['nexttrack', onNext ? () => owner.current.options.onNext?.() : null],
    ];
    for (const [action, handler] of handlers) setHandler(action, handler);
}

function show(owner: RefObject<Shown>) {
    showMetadata(owner.current);
    showState(owner.current);
    showPosition(owner.current);
    showHandlers(owner);
}

function clear() {
    navigator.mediaSession.metadata = null;
    for (const action of ACTIONS) setHandler(action, null);
}

/**
 * Puts what's playing on the lock screen, the notification shade and the OS
 * media controls (title, artist, cover, position), and makes play, pause,
 * seek, previous, next and the keyboard's media keys control your player.
 * The page has one of these: with more than one hook, the one that came last
 * shows, and when it goes the one before shows again. Does nothing where the
 * browser has no Media Session API.
 */
export function useMediaSession(player: MediaSessionPlayer, options: MediaSessionOptions = {}) {
    const { title, artist, album, artwork, onPrevious, onNext } = options;
    const latest = useRef<Shown>({ player, options });
    useLayoutEffect(() => {
        latest.current = { player, options };
    });
    const supported = typeof navigator !== 'undefined' && 'mediaSession' in navigator;

    const art = JSON.stringify(artwork ?? []);
    useEffect(() => {
        if (supported && showing(latest)) showMetadata(latest.current);
    }, [supported, title, artist, album, art]);

    useEffect(() => {
        if (supported && showing(latest)) showState(latest.current);
    }, [supported, player.playing]);

    const { duration, currentTime, playbackRate } = player;
    useEffect(() => {
        if (supported && showing(latest)) showPosition(latest.current);
    }, [supported, duration, currentTime, playbackRate]);

    const hasPrevious = !!onPrevious;
    const hasNext = !!onNext;
    useEffect(() => {
        if (supported && showing(latest)) showHandlers(latest);
    }, [supported, hasPrevious, hasNext]);

    // After the others, so a session that comes shows everything once.
    useEffect(() => {
        if (!supported) return;
        owners.push(latest);
        show(latest);
        return () => {
            const was = showing(latest);
            owners.splice(owners.indexOf(latest), 1);
            const next = owners.at(-1);
            if (!was) return;
            if (next) show(next);
            else clear();
        };
    }, [supported]);
}
