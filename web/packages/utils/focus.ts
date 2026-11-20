const TABBABLE =
    'a[href], button, input:not([type="hidden"]), select, textarea, summary, iframe, [tabindex], [contenteditable]:not([contenteditable="false"])';

/**
 * Where Tab goes from the end of `past`, its contents skipped: the next element that takes focus
 * after it, wrapping round to the first.
 */
export function nextTabbable(past: Element): HTMLElement | null {
    const all = [...document.querySelectorAll<HTMLElement>(TABBABLE)].filter(
        (el) =>
            !past.contains(el) &&
            el.tabIndex >= 0 &&
            !el.matches(':disabled') &&
            !el.closest('[inert]') &&
            el.checkVisibility?.() !== false,
    );
    return all.find((el) => past.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING) ?? all[0] ?? null;
}
