import Button from '@zen/button';
import { useMessages } from '@zen/locale-provider';
import { cx } from '@zen/utils/cx';
import Dialog, { DialogClose, DialogFooter, type DialogProps } from '@zen/dialog';
import { useRef, useState } from 'react';
import { flushSync } from 'react-dom';

/**
 * Confirmation for destructive or irreversible actions. Cancel has focus, so Enter is the safe choice.
 * An `onConfirm` that returns a promise is waited for: the confirm button spins and the dialog stays
 * until it settles, then closes, or stays open for another try if it rejects.
 */
export default function ConfirmDialog({
    open,
    onOpenChange,
    title,
    description,
    confirmLabel,
    cancelLabel: cancelLabelProp,
    tone = 'default',
    onConfirm,
    className,
    ...rest
}: ConfirmDialogProps) {
    const m = useMessages();
    const cancelLabel = cancelLabelProp ?? m.cancel;
    const [busy, setBusy] = useState(false);
    const confirmButton = useRef<HTMLButtonElement>(null);
    const confirm = () => {
        const done = onConfirm();
        if (!(done instanceof Promise)) return onOpenChange(false);
        setBusy(true);
        done.then(
            () => {
                setBusy(false);
                onOpenChange(false);
            },
            () => {
                // Busy, it was disabled, which took focus from it: give it back for another try.
                flushSync(() => setBusy(false));
                confirmButton.current?.focus();
            },
        );
    };
    return (
        <Dialog
            {...rest}
            role="alertdialog"
            open={open}
            onOpenChange={(next) => {
                if (!busy) onOpenChange(next);
            }}
            title={title}
            description={description}
            className={cx('w-[26rem]', className)}
        >
            <DialogFooter>
                <DialogClose variant="outline" autoFocus disabled={busy}>
                    {cancelLabel}
                </DialogClose>
                <Button ref={confirmButton} tone={tone} loading={busy} onClick={confirm}>
                    {confirmLabel}
                </Button>
            </DialogFooter>
        </Dialog>
    );
}

/** Other props (data-*, an id) go on the <dialog>. */
export interface ConfirmDialogProps extends Omit<DialogProps, 'children' | 'role' | 'onOpenChange'> {
    onOpenChange: (open: boolean) => void;
    confirmLabel: string;
    cancelLabel?: string;
    /** `negative` for a destructive action: the confirm button is red. */
    tone?: 'default' | 'negative';
    /**
     * Does the action. Return a promise to keep the dialog open, busy, until it settles: it closes when
     * the promise fulfils and stays open for another try when it rejects (say why yourself, e.g. a toast).
     * Meanwhile Cancel, Escape and the close button wait.
     */
    onConfirm: () => void | Promise<unknown>;
}
