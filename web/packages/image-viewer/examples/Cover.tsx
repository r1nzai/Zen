import { ImageViewer } from '@rinzai/zen';
import { useState } from 'react';

const COVER =
    'data:image/svg+xml;utf8,' +
    encodeURIComponent(
        '<svg xmlns="http://www.w3.org/2000/svg" width="640" height="640"><defs><linearGradient id="g" x2="1" y2="1"><stop offset="0" stop-color="#a855f7"/><stop offset="1" stop-color="#f472b6"/></linearGradient><radialGradient id="l" cx=".3" cy=".25" r=".6"><stop offset="0" stop-color="#fff" stop-opacity=".35"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient></defs><rect width="640" height="640" fill="url(#g)"/><rect width="640" height="640" fill="url(#l)"/></svg>',
    );

/** Click the cover to see it large; anywhere, Close or Escape puts it back. */
export default function Cover() {
    const [open, setOpen] = useState(false);
    return (
        <div className="flex items-end gap-5">
            <button
                type="button"
                aria-label="Show the cover"
                onClick={() => setOpen(true)}
                className="focus-ring size-40 shrink-0 cursor-pointer overflow-hidden rounded-xl outline-hidden"
            >
                <img src={COVER} alt="" className="size-full" />
            </button>
            <div className="flex flex-col gap-1">
                <span className="text-muted-foreground text-xs">Album</span>
                <span className="text-3xl font-semibold tracking-tight">Aurora</span>
                <span className="text-muted-foreground text-sm">Halcyon Drift · 2026</span>
            </div>
            <ImageViewer open={open} onOpenChange={setOpen} src={COVER} alt="Aurora, by Halcyon Drift" />
        </div>
    );
}
