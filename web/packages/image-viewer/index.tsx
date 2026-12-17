import Button from '@zen/button';
import Spinner from '@zen/spinner';
import { useModal } from '@zen/dialog';
import { useMessages } from '@zen/locale-provider';
import { cx } from '@zen/utils/cx';
import { useMergedRefs } from '@zen/utils/refs';
import { ComponentProps, HTMLAttributeReferrerPolicy, useRef, useState } from 'react';

/**
 * A picture shown large over the page, as a music app opens album art: centred at its own size, at
 * most 40rem and inside the window, over the page dimmed and gone grey, with Close under it. A
 * click anywhere, Close or Escape closes it. It's a modal <dialog> named by `alt`: focus goes in
 * and comes back, and it grows out of what opened it. While the picture loads a muted square
 * holds its place, a spinner in it; if it can't be had, `fallbackSrc` is shown instead, or the
 * square stays.
 */
export default function ImageViewer({
    open,
    onOpenChange,
    src,
    fallbackSrc,
    alt,
    referrerPolicy,
    className,
    ref: refProp,
    ...rest
}: ImageViewerProps) {
    const m = useMessages();
    const ref = useRef<HTMLDialogElement>(null);
    const merged = useMergedRefs(ref, refProp);
    const [shown, setShown] = useState(src);
    const [state, setState] = useState<'loading' | 'loaded' | 'failed'>('loading');
    const [given, setGiven] = useState({ src, fallbackSrc });
    if (given.src !== src || given.fallbackSrc !== fallbackSrc) {
        setGiven({ src, fallbackSrc });
        setShown(src);
        setState('loading');
    }
    useModal(ref, open);
    const fail = () => (fallbackSrc && shown !== fallbackSrc ? setShown(fallbackSrc) : setState('failed'));
    return (
        <dialog
            {...rest}
            ref={merged}
            aria-label={alt}
            className={cx(
                'zen__dialog m-auto max-h-none max-w-none flex-col items-center gap-3 overflow-visible bg-transparent p-0 outline-hidden open:flex',
                // Dimmed and grey, not blurred: the picture is the only colour left.
                'backdrop:bg-[color:var(--backdrop-scrim,oklch(0_0_0/0.5))] backdrop:backdrop-grayscale',
                className,
            )}
            onCancel={(e) => {
                e.preventDefault();
                onOpenChange(false);
            }}
            onClick={() => onOpenChange(false)}
        >
            <img
                key={shown}
                src={shown}
                alt={alt}
                referrerPolicy={referrerPolicy}
                draggable={false}
                // Settled before React was listening (hydrating a page that already had it, or from
                // the cache), it won't say so again.
                ref={(img) => {
                    if (img?.complete) (img.naturalWidth ? setState('loaded') : fail());
                }}
                onLoad={() => setState('loaded')}
                onError={fail}
                className={cx(
                    'max-h-[min(40rem,calc(100dvh-7rem))] max-w-[min(40rem,calc(100vw-2rem))] rounded-xl object-contain shadow-[var(--glass-shadow)]',
                    state === 'loaded' ? 'block' : 'hidden',
                )}
            />
            {state !== 'loaded' && (
                <div
                    role="img"
                    aria-label={alt}
                    className="bg-tint/[0.06] text-muted-foreground grid size-[min(20rem,calc(100vw-2rem),calc(100dvh-7rem))] place-items-center rounded-xl"
                >
                    {state === 'loading' && <Spinner className="size-6" />}
                </div>
            )}
            <Button variant="ghost" size="sm">
                {m.close}
            </Button>
        </dialog>
    );
}

/** Other props (data-*, an id) go on the <dialog>. */
export interface ImageViewerProps extends Omit<ComponentProps<'dialog'>, 'open' | 'children'> {
    open: boolean;
    /** Asked to close (a click anywhere, Close, Escape): set `open` from it. */
    onOpenChange: (open: boolean) => void;
    /** The picture at full size: a large source, not the thumbnail that opened it. */
    src: string;
    /** Shown if `src` can't be had: a smaller copy already at hand, say. */
    fallbackSrc?: string;
    /** What the picture shows; names the dialog too. */
    alt: string;
    /** The <img>'s referrerPolicy: "no-referrer" for hosts that refuse a page's referrer. */
    referrerPolicy?: HTMLAttributeReferrerPolicy;
}
