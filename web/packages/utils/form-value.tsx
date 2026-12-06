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
 * the control is disabled, as the browser skips a disabled field).
 */
export function FormValue({
    name,
    value,
    onReset,
    required = false,
}: {
    name?: string;
    value: string | readonly string[];
    onReset?: () => void;
    required?: boolean;
}) {
    // A nameless input: never submitted, but always there to find the form by. Not `disabled`:
    // InputGroup (and any :has(:disabled) style) would read the whole control as disabled.
    const anchor = useRef<HTMLInputElement>(null);
    useFormReset(anchor, onReset);
    return (
        <>
            <input ref={anchor} type="hidden" />
            {name &&
                (typeof value === 'string' ? [value] : value).map((v, i) => (
                    <input key={i} type="hidden" name={name} value={v} />
                ))}
            {required && (
                // A hidden input isn't validated: this one is, unseen and out of the tab order, just
                // after the control, where the browser points its "Please fill in this field".
                <input
                    tabIndex={-1}
                    aria-hidden
                    required
                    value={(typeof value === 'string' ? value : value.join(' ')).trim() ? 'filled' : ''}
                    onChange={() => {}}
                    className="pointer-events-none absolute m-0 size-px p-0 opacity-0"
                />
            )}
        </>
    );
}
