import { fireEvent, render, screen } from '@testing-library/react';

import ImageViewer from './index';

const viewer = (onOpenChange = () => {}, open = true) => (
    <ImageViewer open={open} onOpenChange={onOpenChange} src="/cover-640.jpg" alt="Aurora, by Halcyon Drift" />
);

describe('ImageViewer', () => {
    it('opens as a modal dialog named by the picture, showing the large source', () => {
        render(viewer());
        const dialog = screen.getByRole('dialog', { name: 'Aurora, by Halcyon Drift' });
        expect((dialog as HTMLDialogElement).open).toBe(true);
        expect(screen.getByRole('img', { name: 'Aurora, by Halcyon Drift' })).toHaveAttribute('src', '/cover-640.jpg');
        expect(screen.getByRole('button', { name: 'Close' })).toBeInTheDocument();
    });

    it('greys out and dims the page behind it, without blurring it', () => {
        render(viewer());
        const dialog = screen.getByRole('dialog');
        expect(dialog).toHaveClass('backdrop:backdrop-grayscale');
        expect(dialog.className).not.toMatch(/backdrop-blur/);
    });

    it('asks to close on a click anywhere (the picture, the scrim, Close) and on Escape', () => {
        const onOpenChange = vi.fn();
        render(viewer(onOpenChange));
        fireEvent.click(screen.getByRole('img'));
        fireEvent.click(screen.getByRole('dialog'));
        fireEvent.click(screen.getByRole('button', { name: 'Close' }));
        const cancel = new Event('cancel', { cancelable: true });
        fireEvent(screen.getByRole('dialog'), cancel);
        expect(onOpenChange.mock.calls).toEqual([[false], [false], [false], [false]]);
        expect(cancel.defaultPrevented).toBe(true);
    });

    it('stays shut until open, and shuts when open turns false', () => {
        const { rerender } = render(viewer(undefined, false));
        const dialog = document.querySelector('dialog')!;
        expect(dialog.open).toBe(false);
        rerender(viewer(undefined, true));
        expect(dialog.open).toBe(true);
        rerender(viewer(undefined, false));
        expect(dialog.open).toBe(false);
    });
});
