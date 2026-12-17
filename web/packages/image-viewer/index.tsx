import Button from '@zen/button';
import { useModal } from '@zen/dialog';
import { useMessages } from '@zen/locale-provider';
import { cx } from '@zen/utils/cx';
import { useMergedRefs } from '@zen/utils/refs';
import { ComponentProps, useRef } from 'react';

/**
 * A picture shown large over the page, as a music app opens album art: centred at its own size, at
 * most 40rem and inside the window, over the page dimmed and gone grey, with Close under it. A
 * click anywhere, Close or Escape closes it. It's a modal <dialog> named by `alt`: focus goes in
 * and comes back, and it grows out of what opened it.
 */
export default function ImageViewer({ open, onOpenChange, src, alt, className, ref: refProp, ...rest }: ImageViewerProps) {
    const m = useMessages();
    const ref = useRef<HTMLDialogElement>(null);
    const merged = useMergedRefs(ref, refProp);
    useModal(ref, open);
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
                src={src}
                alt={alt}
                draggable={false}
                className="block max-h-[min(40rem,calc(100dvh-7rem))] max-w-[min(40rem,calc(100vw-2rem))] rounded-xl object-contain shadow-[var(--glass-shadow)]"
            />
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
    /** What the picture shows; names the dialog too. */
    alt: string;
}
