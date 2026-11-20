import { Button, ConfirmDialog } from '@rinzai/zen';
import { useState } from 'react';

/** An `onConfirm` that returns a promise keeps the dialog open, the button spinning, until it's done. */
export default function Confirm() {
    const [open, setOpen] = useState(false);
    return (
        <>
            <Button tone="negative" onClick={() => setOpen(true)}>
                Delete goal
            </Button>
            <ConfirmDialog
                open={open}
                onOpenChange={setOpen}
                title="Delete this goal?"
                description="Its progress history is removed too. This can't be undone."
                confirmLabel="Delete"
                tone="negative"
                // Stands in for a request; were it to reject, the dialog would stay open to try again.
                onConfirm={() => new Promise((done) => setTimeout(done, 1200))}
            />
        </>
    );
}
