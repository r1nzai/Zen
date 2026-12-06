import { RefObject, useEffect, useRef } from 'react';

/** Calls `onReset` when the form the element is in is reset. */
export function useFormReset(element: RefObject<HTMLInputElement | null>, onReset: (() => void) | undefined) {
    const reset = useRef(onReset);
    useEffect(() => {
        reset.current = onReset;
    });
    useEffect(() => {
        const form = element.current?.form;
        if (!form) return;
        const onFormReset = () => reset.current?.();
        form.addEventListener('reset', onFormReset);
        return () => form.removeEventListener('reset', onFormReset);
    });
}

/**
 * A custom control's part in a form: hidden inputs carrying its value under
 * `name` (one per item for a list, as a native multiple select submits), so
 * FormData and native submission see it, and `onReset` when the form is reset
 * (to go back to the control's first value). `required` holds the form back
 * while there's no value, as a native required field does (pass false while
 * the control is disabled, as the browser skips a disabled field). The browser
 * points its "Please fill in this field" at the control: the trigger of the
 * popup `anchor` names, or else the element FormValue is rendered in.
 */
export function FormValue({
    name,
    value,
    onReset,
    required = false,
    anchor,
}: {
    name?: string;
    value: string | readonly string[];
    onReset?: () => void;
    required?: boolean;
    anchor?: string;
}) {
    // A nameless input: never submitted, but always there to find the form by. Not `disabled`:
    // InputGroup (and any :has(:disabled) style) would read the whole control as disabled.
    const formAnchor = useRef<HTMLInputElement>(null);
    useFormReset(formAnchor, onReset);
    return (
        <>
            <input ref={formAnchor} type="hidden" />
            {name &&
                (typeof value === 'string' ? [value] : value).map((v, i) => (
                    <input key={i} type="hidden" name={name} value={v} />
                ))}
            {required && (
                // A hidden input isn't validated: this one is, unseen and out of the tab order. When the
                // form is refused, it moves under the control, where the browser points its message.
                <input
                    tabIndex={-1}
                    aria-hidden
                    required
                    value={(typeof value === 'string' ? value : value.join(' ')).trim() ? 'filled' : ''}
                    onChange={() => {}}
                    onInvalid={(e) => {
                        const control = controlOf(e.currentTarget, anchor);
                        if (control) placeUnder(e.currentTarget, control);
                    }}
                    onKeyDown={(e) => {
                        // The browser focused this one to show its message; keys belong to the control.
                        if (e.key === 'Tab') return;
                        const control = controlOf(e.currentTarget, anchor);
                        focusTarget(control)?.focus();
                    }}
                    className="pointer-events-none absolute top-0 left-0 m-0 size-px p-0 opacity-0"
                />
            )}
        </>
    );
}

function controlOf(input: HTMLInputElement, anchor: string | undefined) {
    return anchor ? document.querySelector<HTMLElement>(`[data-zen-anchor="${anchor}"]`) : input.parentElement;
}

function focusTarget(control: HTMLElement | null) {
    if (!control || control.tabIndex >= 0) return control;
    return control.querySelector<HTMLElement>('input:not([type=hidden]):not([aria-hidden]), [tabindex="0"]');
}

/** Puts `input` (absolute) just inside the bottom of `control`, 12px in, as a native field's message sits. */
function placeUnder(input: HTMLInputElement, control: HTMLElement) {
    for (let i = 0; i < 2; i++) {
        const to = control.getBoundingClientRect();
        const at = input.getBoundingClientRect();
        input.style.left = `${input.offsetLeft + to.left + 12 - at.left}px`;
        input.style.top = `${input.offsetTop + to.bottom - 1 - at.top}px`;
    }
}
