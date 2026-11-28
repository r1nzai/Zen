import { Button, useToast } from '@rinzai/zen';
import { useRef } from 'react';

/** One toast through a task: it stays while the work runs (timeout 0), then says how it went (update), or goes when it's cancelled (dismiss). */
export default function Progress() {
    const toast = useToast();
    const upload = useRef<{ id: number; timer: ReturnType<typeof setTimeout> } | null>(null);

    const start = () => {
        if (upload.current) return;
        const id = toast('Uploading statement…', { description: 'march-2026.pdf', timeout: 0 });
        const timer = setTimeout(() => {
            toast.update(id, 'Statement uploaded', { description: '42 entries to review.', tone: 'positive' });
            upload.current = null;
        }, 2500);
        upload.current = { id, timer };
    };

    const cancel = () => {
        if (!upload.current) return;
        clearTimeout(upload.current.timer);
        toast.dismiss(upload.current.id);
        upload.current = null;
    };

    return (
        <div className="flex flex-wrap gap-3">
            <Button onClick={start}>Upload statement</Button>
            <Button variant="outline" onClick={cancel}>
                Cancel upload
            </Button>
        </div>
    );
}
