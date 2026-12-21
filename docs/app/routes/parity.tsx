import { useEffect } from 'react';
import { useParams } from 'react-router';

import { FIXTURES, SIZE } from '../parity/fixtures';

/** One parity scene, fixed at the top left over everything else. Dev server only. */
// Route types aren't generated for it: typegen runs as a production build, where it doesn't exist.
export default function Parity() {
    const { name = '' } = useParams();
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
            {Fixture ? <Fixture /> : `no fixture ${name}`}
        </div>
    );
}
