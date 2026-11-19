import { useRef } from 'react';

import { fold } from './fold';
import { isShortcut } from './keys';

/**
 * Type to jump, as in a native list: keys typed within 700ms of each other search together. Give
 * each key the items' labels and the index of the one you're on (-1 for none). Returns the index
 * to move to (the current one when nothing matches), or null when the key isn't typing, so it's
 * yours. Space is typing only while a search goes on.
 */
export function useTypeahead(
    locale: string,
): (
    e: { key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean },
    labels: readonly string[],
    current: number,
) => number | null {
    const typed = useRef({ text: '', at: 0 });
    return (e, labels, current) => {
        const now = Date.now();
        const going = typed.current.text !== '' && now - typed.current.at < 700;
        if (e.key.length !== 1 || isShortcut(e) || (e.key === ' ' && !going)) return null;
        const text = (going ? typed.current.text : '') + e.key;
        typed.current = { text, at: now };
        return find(text, labels, current, locale);
    };
}

/**
 * A letter, or the same one again, moves on to the next label starting with it; more letters
 * may stay on the current label. Case and accents don't count.
 */
function find(text: string, labels: readonly string[], current: number, locale: string): number {
    const typed = fold(text, locale);
    if (!typed) return current;
    const first = String.fromCodePoint(typed.codePointAt(0)!);
    const again = typed.replaceAll(first, '') === '';
    const prefix = again ? first : typed;
    const start = again ? current + 1 : Math.max(current, 0);
    for (let n = 0; n < labels.length; n++) {
        const i = (start + n) % labels.length;
        if (fold(labels[i].trimStart(), locale).startsWith(prefix)) return i;
    }
    return current;
}
