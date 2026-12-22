import { useEffect } from 'react';
import { useParams, useSearchParams } from 'react-router';

import { FIXTURES, SIZE } from '../parity/fixtures';

/** One parity scene, fixed at the top left over everything else. Dev server only. */
// Route types aren't generated for it: typegen runs as a production build, where it doesn't exist.
export default function Parity() {
    const { name = '' } = useParams();
    const framed = useSearchParams()[0].has('framed');
    const Fixture = FIXTURES[name];
    // Headless Edge's virtual time doesn't move compositor animations (a clip-path reveal): ended ones are drawn ended.
    useEffect(() => {
        const timer = setInterval(() => {
            for (const a of document.getAnimations()) {
                if (a.playState === 'running' && a.effect?.getComputedTiming().endTime !== Infinity) a.finish();
            }
        }, 100);
        return () => clearInterval(timer);
    }, []);
    // Windows makes no window as narrow as a scene, and dialogs go by the window: in a frame it's exact.
    if (framed) {
        const style = { position: 'fixed', inset: 0, zIndex: 2147483647, border: 0, ...SIZE } as const;
        return <iframe title={name} src={`/parity/${name}`} style={style} />;
    }
    return (
        <div
            data-parity={name}
            style={{
                position: 'fixed',
                top: 0,
                left: 0,
                zIndex: 2147483647,
                ...SIZE,
                padding: 16,
                boxSizing: 'border-box',
                background: 'oklch(var(--background))',
                fontFamily: 'var(--font-sans)',
                overflow: 'hidden',
            }}
        >
            {/* The page's scrollbar would take its room from dialogs. */}
            <style>{'html { overflow: hidden !important; scrollbar-gutter: auto !important; }'}</style>
            {Fixture ? <Fixture /> : `no fixture ${name}`}
        </div>
    );
}
