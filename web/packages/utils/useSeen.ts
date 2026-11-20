import { RefObject, useEffect, useState } from 'react';

import { useHydrated } from './useHydrated';

/** True once the element has been on screen; it stays true. */
export function useSeen(ref: RefObject<Element | null>): boolean {
    const [seen, setSeen] = useState(false);
    // Without IntersectionObserver nothing can tell: shown as seen, after hydration so the server's HTML matches.
    const unobservable = useHydrated() && typeof IntersectionObserver === 'undefined';
    useEffect(() => {
        const el = ref.current;
        if (seen || unobservable || !el) return;
        const observer = new IntersectionObserver((entries) => {
            if (entries.some((e) => e.isIntersecting)) setSeen(true);
        });
        observer.observe(el);
        return () => observer.disconnect();
    }, [ref, seen, unobservable]);
    return seen || unobservable;
}
