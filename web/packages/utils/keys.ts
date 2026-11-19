/** Alt, Ctrl or ⌘ is held: the key is a shortcut (the browser's Back and Forward, a jump by word), not a component's to take. */
export function isShortcut(e: { altKey: boolean; ctrlKey: boolean; metaKey: boolean }): boolean {
    return e.altKey || e.ctrlKey || e.metaKey;
}
