import { cx } from '@zen/utils/cx';
import { applyGraphicsMode } from '@zen/utils/graphics';
import { reducedMotion } from '@zen/utils/motion';
import { useMergedRefs } from '@zen/utils/refs';
import { ComponentProps, CSSProperties, useEffect, useRef } from 'react';

/**
 * Fixed page background: slow aurora glows over a faint pattern (topographic
 * contours or a dot grid), with a light that follows the pointer. It also
 * lights `.glow-edge` and `.glow-border` borders (cards, outline buttons,
 * dialogs, fields) near the pointer. Render once, behind everything.
 */
export default function Backdrop({ pattern, topoSrc, className, style, ref: refProp, ...rest }: BackdropProps) {
    const kind = pattern ?? (topoSrc ? 'contours' : 'dots');

    const own = useRef<HTMLDivElement>(null);
    const ref = useMergedRefs(own, refProp);

    useEffect(() => (own.current ? lightUp(own.current) : undefined), []);

    // The aurora steps 6 times a second, but a running custom-property animation
    // restyles every frame: hold it paused and step its clock instead.
    useEffect(() => {
        const aurora = own.current?.querySelector('.zen-aurora');
        if (!aurora?.getAnimations) return;
        let last = performance.now();
        const tick = () => {
            const now = performance.now();
            // Read all, then move: reading after a move restyles again.
            const drifting = aurora
                .getAnimations()
                .filter((a) => a.effect?.getTiming().iterations === Infinity)
                .map((a) => [a, a.playState === 'paused' ? Number(a.currentTime ?? 0) : null] as const);
            for (const [a, time] of drifting) {
                if (time === null) a.pause();
                else a.currentTime = time + (now - last);
            }
            last = now;
        };
        tick();
        const timer = window.setInterval(tick, 1000 / 6);
        return () => clearInterval(timer);
    }, []);

    // The contour image is drawn once into a bitmap at the backdrop's exact pixel
    // size (again after a resize) and used as the mask from then on. Otherwise a
    // vector image (thousands of path segments) is re-drawn every time the lit
    // layer repaints, i.e. on every pointer move; at 1440p that took ~20ms of GPU.
    // Same pixels: the image is fitted the way the CSS mask fits it (centre, cover).
    useEffect(() => {
        const el = own.current;
        if (!topoSrc || !el || typeof document === 'undefined') return;
        let bitmapUrl = '';
        let cancelled = false;
        let timer = 0;
        const image = new Image();
        image.src = topoSrc;
        const render = async () => {
            try {
                await image.decode();
                const dpr = window.devicePixelRatio || 1;
                const w = Math.round(el.clientWidth * dpr);
                const h = Math.round(el.clientHeight * dpr);
                if (!w || !h) return;
                const canvas = document.createElement('canvas');
                canvas.width = w;
                canvas.height = h;
                const nw = image.naturalWidth || w;
                const nh = image.naturalHeight || h;
                const scale = Math.max(w / nw, h / nh);
                canvas
                    .getContext('2d')
                    ?.drawImage(image, (w - nw * scale) / 2, (h - nh * scale) / 2, nw * scale, nh * scale);
                const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done));
                if (cancelled || !blob) return;
                const next = URL.createObjectURL(blob);
                el.style.setProperty('--zen-topo', `url("${next}")`);
                if (bitmapUrl) URL.revokeObjectURL(bitmapUrl);
                bitmapUrl = next;
            } catch {
                // Not drawable (e.g. a cross-origin image): keep using it as it is.
            }
        };
        void render();
        const resizes =
            typeof ResizeObserver === 'undefined'
                ? null
                : new ResizeObserver(() => {
                      clearTimeout(timer);
                      timer = window.setTimeout(render, 200);
                  });
        resizes?.observe(el);
        return () => {
            cancelled = true;
            clearTimeout(timer);
            resizes?.disconnect();
            if (bitmapUrl) URL.revokeObjectURL(bitmapUrl);
            el.style.setProperty('--zen-topo', `url("${topoSrc}")`);
        };
    }, [topoSrc]);

    return (
        <div
            {...rest}
            ref={ref}
            className={cx('zen-backdrop', className)}
            data-pattern={kind}
            aria-hidden
            style={{ ...(topoSrc && ({ '--zen-topo': `url("${topoSrc}")` } as CSSProperties)), ...style }}
        >
            <div className="zen-aurora" />
            {kind === 'contours' ? (
                <>
                    <div className="zen-topo" />
                    <div className="zen-topo zen-topo--lit">
                        <div className="zen-light" />
                    </div>
                </>
            ) : (
                <>
                    <div className="zen-dots" />
                    <div className="zen-dots zen-dots--ambient" />
                    <div className="zen-dots zen-dots--lit">
                        <div className="zen-light" />
                    </div>
                </>
            )}
            <div className="zen-vignette" />
        </div>
    );
}

// One pointer light for the page, however many Backdrops are mounted: the first starts it, each
// moves its own .zen-light, and the last one to go stops it.
const backdrops = new Set<HTMLElement>();
let stop: (() => void) | null = null;

function lightUp(backdrop: HTMLElement): () => void {
    backdrops.add(backdrop);
    if (!stop) stop = track();
    return () => {
        backdrops.delete(backdrop);
        if (backdrops.size === 0) {
            stop?.();
            stop = null;
        }
    };
}

/** Follows the pointer for every Backdrop and glow edge; returns how to stop. */
function track(): (() => void) | null {
    const root = document.documentElement;
    let frame = 0;
    // The light trails the pointer (x/y chase tx/ty) by --glow-trail, so it moves like one
    // physical light across every surface rather than a cursor highlight: no overshoot,
    // settled in about three times the trail. Instant with reduced motion.
    const trail = () => {
        const value = getComputedStyle(root).getPropertyValue('--glow-trail').trim();
        const ms = parseFloat(value) * (value.endsWith('ms') ? 1 : value.endsWith('s') ? 1000 : 1);
        return Number.isFinite(ms) && ms > 0 && !reducedMotion() ? ms : 0;
    };
    let x = -9999;
    let y = -9999;
    let tx = -9999;
    let ty = -9999;
    let last = 0;
    // Moves each backdrop's pointer light (the .zen-light box) and publishes the pointer,
    // for every .glow-edge/.glow-border element, in that element's own coordinates
    // (--gx/--gy). Per-element values stay exact inside transformed, masked
    // or scrolling containers, where viewport-fixed backgrounds don't.
    //
    // Per frame: read every element's box first, then write (interleaving the two
    // forces a layout per element). Only elements within reach of the light are
    // updated; the rest are parked once, so they aren't repainted every frame.
    // Values are only written when they change: scrolling fires this every
    // frame, and each write restyles and repaints the element.
    const REACH = 400; // the edge glow's gradient radius is 360px
    const parked = new WeakSet<HTMLElement>();
    let out = true;
    const written = new WeakMap<HTMLElement, string>();
    // Only edges within reach of the view can be near the pointer, which is in it: the rest
    // aren't measured. An edge not yet seen by the observer is measured until it is.
    const away = new WeakSet<Element>();
    const observed = new Set<Element>();
    const sight =
        typeof IntersectionObserver === 'undefined'
            ? null
            : new IntersectionObserver(
                  (entries) => {
                      for (const e of entries) {
                          if (e.isIntersecting) away.delete(e.target);
                          else away.add(e.target);
                      }
                  },
                  { rootMargin: `${REACH}px` },
              );
    // As attributes where CSS can read them (theme.css): an inline property restyles all inside the element.
    const [GX, GY] =
        typeof CSS !== 'undefined' && CSS.supports?.('width', 'attr(x type(<length>))')
            ? ['data-zen-gx', 'data-zen-gy']
            : ['--gx', '--gy'];
    const set = (el: HTMLElement, name: string, value: string) =>
        name.startsWith('data-') ? el.setAttribute(name, value) : el.style.setProperty(name, value);
    const write = (el: HTMLElement, gx: string, gy: string, xName = GX, yName = GY) => {
        const key = gx + ' ' + gy;
        if (written.get(el) === key) return;
        written.set(el, key);
        set(el, xName, gx);
        set(el, yName, gy);
    };
    const apply = (now: number) => {
        frame = 0;
        // A frame's worth at most: after the light has been still, it starts easing, not jumping.
        const dt = Math.min(now - last, 1000 / 60);
        last = now;
        const ms = trail();
        const k = ms ? 1 - Math.exp(-dt / ms) : 1;
        x += (tx - x) * k;
        y += (ty - y) * k;
        if (Math.abs(tx - x) < 0.5 && Math.abs(ty - y) < 0.5) {
            x = tx;
            y = ty;
        } else schedule();
        const all = document.querySelectorAll<HTMLElement>('.glow-edge, .glow-border');
        if (sight) {
            const present = new Set<Element>(all);
            for (const el of observed) {
                if (present.has(el)) continue;
                sight.unobserve(el);
                observed.delete(el);
            }
            for (const el of present) {
                if (observed.has(el)) continue;
                sight.observe(el);
                observed.add(el);
            }
        }
        const els = Array.from(all).filter((el) => !away.has(el));
        const rects = els.map((el) => el.getBoundingClientRect());
        const boxes = Array.from(backdrops, (b) => [b, b.getBoundingClientRect()] as const);
        // A backdrop's own light is a small box moved to the pointer: only the
        // box changes, so only where it was and is gets repainted. (A change on the
        // backdrop itself would repaint the whole full-screen layer.) Positioned in
        // the backdrop's own box, which is the viewport unless an ancestor contains
        // it (a transformed frame, as in the docs examples). Pointer gone: the light
        // fades out where it is (CSS, data-pointer).
        const state = out ? 'out' : 'in';
        if (root.dataset.zenPointer !== state) root.dataset.zenPointer = state;
        for (const [backdrop, box] of boxes) {
            if (backdrop.dataset.pointer !== state) backdrop.dataset.pointer = state;
            const light = backdrop.querySelector<HTMLElement>('.zen-light');
            if (light && !out)
                write(light, `${Math.round(x - box.left)}px`, `${Math.round(y - box.top)}px`, 'left', 'top');
        }
        els.forEach((el, i) => {
            const r = rects[i];
            const near = x > r.left - REACH && x < r.right + REACH && y > r.top - REACH && y < r.bottom + REACH;
            if (near) {
                write(el, `${Math.round(x - r.left)}px`, `${Math.round(y - r.top)}px`);
                parked.delete(el);
            } else if (!parked.has(el)) {
                write(el, '-9999px', '-9999px');
                parked.add(el);
            }
        });
    };
    const schedule = () => {
        if (!frame) frame = requestAnimationFrame(apply);
    };
    const onMove = (e: PointerEvent) => {
        tx = e.clientX;
        ty = e.clientY;
        // Coming in: the light appears where the pointer is, not sliding in from off-screen.
        if (out) {
            x = tx;
            y = ty;
        }
        out = false;
        schedule();
    };
    // Going out: the lights stay where they are and fade (CSS, data-zen-pointer).
    const onLeave = () => {
        out = true;
        schedule();
    };
    // Touch screens have no hovering pointer to follow; tracking it would just
    // re-measure every card on each scroll frame, which makes phones stutter.
    // Without a GPU (lite graphics) the lights are off, so there's nothing to track either.
    if (window.matchMedia?.('(hover: none), (pointer: coarse)').matches || applyGraphicsMode() === 'lite') return null;
    root.dataset.zenPointer = 'out';
    window.addEventListener('pointermove', onMove, { passive: true });
    root.addEventListener('pointerleave', onLeave);
    // Content moves under a still pointer when scrolling. Re-aim the lights once
    // the scroll settles, not on every frame: each update repaints the edge of every
    // card near the pointer, which made long pages stutter. Meanwhile the light
    // simply rides along with the card.
    let settle = 0;
    const onScroll = () => {
        clearTimeout(settle);
        settle = window.setTimeout(schedule, 120);
    };
    window.addEventListener('scroll', onScroll, { passive: true, capture: true });
    window.addEventListener('resize', schedule, { passive: true });
    return () => {
        window.removeEventListener('pointermove', onMove);
        root.removeEventListener('pointerleave', onLeave);
        window.removeEventListener('scroll', onScroll, { capture: true });
        clearTimeout(settle);
        window.removeEventListener('resize', schedule);
        cancelAnimationFrame(frame);
        sight?.disconnect();
        delete root.dataset.zenPointer;
    };
}

/** Other props (data-*, an id) go on the backdrop layer. */
export interface BackdropProps extends Omit<ComponentProps<'div'>, 'children'> {
    /** Background pattern. Defaults to contours when `topoSrc` is given, dots otherwise. */
    pattern?: 'contours' | 'dots';
    /** URL of a contour-line image (strokes on transparent), used as a mask. */
    topoSrc?: string;
    /** Classes for the backdrop layer (e.g. a view-transition-name). */
    className?: string;
}
