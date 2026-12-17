import { fireEvent, render, screen } from '@testing-library/react';

import ImageViewer from './index';

const viewer = (onOpenChange = () => {}, open = true) => (
    <ImageViewer
        open={open}
        onOpenChange={onOpenChange}
        src="/cover-640.jpg"
        fallbackSrc="/cover-300.jpg"
        alt="Aurora, by Halcyon Drift"
        referrerPolicy="no-referrer"
    />
);
const picture = () => document.querySelector('img')!;
const placeholder = () => document.querySelector('[role="img"]');

describe('ImageViewer', () => {
    it('opens as a modal dialog named by the picture, showing the large source', () => {
        render(viewer());
        const dialog = screen.getByRole('dialog', { name: 'Aurora, by Halcyon Drift' });
        expect((dialog as HTMLDialogElement).open).toBe(true);
        expect(picture()).toHaveAttribute('src', '/cover-640.jpg');
        expect(picture()).toHaveAttribute('alt', 'Aurora, by Halcyon Drift');
        expect(picture()).toHaveAttribute('referrerpolicy', 'no-referrer');
        expect(screen.getByRole('button', { name: 'Close' })).toBeInTheDocument();
    });

    it("has its own motion, not a dialog's growing out of what opened it", () => {
        render(viewer());
        const dialog = screen.getByRole('dialog');
        expect(dialog).toHaveClass('zen__viewer');
        expect(dialog).not.toHaveClass('zen__dialog');
        expect(dialog).not.toHaveAttribute('data-zen-from');
    });

    it('asks to close on a click anywhere (the picture, the scrim, Close) and on Escape', () => {
        const onOpenChange = vi.fn();
        render(viewer(onOpenChange));
        fireEvent.click(picture());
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

    it('holds the place with a spinner while it loads, then shows the picture', () => {
        render(viewer());
        expect(picture()).toHaveClass('hidden');
        expect(placeholder()).toHaveAccessibleName('Aurora, by Halcyon Drift');
        expect(placeholder()!.querySelector('.zen__spinner')).not.toBeNull();
        fireEvent.load(picture());
        expect(picture()).toHaveClass('block');
        expect(placeholder()).toBeNull();
    });

    it("shows fallbackSrc if the picture can't be had, and an empty square if that can't either", () => {
        render(viewer());
        fireEvent.error(picture());
        expect(picture()).toHaveAttribute('src', '/cover-300.jpg');
        expect(placeholder()!.querySelector('.zen__spinner')).not.toBeNull();
        fireEvent.error(picture());
        expect(picture()).toHaveClass('hidden');
        expect(placeholder()).toHaveAccessibleName('Aurora, by Halcyon Drift');
        expect(placeholder()!.querySelector('.zen__spinner')).toBeNull();
    });

    it('shows a picture that loaded before React was listening (hydrated, or from the cache)', () => {
        const proto = HTMLImageElement.prototype;
        const complete = vi.spyOn(proto, 'complete', 'get').mockReturnValue(true);
        const width = vi.spyOn(proto, 'naturalWidth', 'get').mockReturnValue(640);
        render(viewer());
        expect(picture()).toHaveClass('block');
        expect(placeholder()).toBeNull();
        complete.mockRestore();
        width.mockRestore();
    });

    it('loads a new src afresh', () => {
        const { rerender } = render(viewer());
        fireEvent.load(picture());
        rerender(<ImageViewer open onOpenChange={() => {}} src="/other-640.jpg" alt="Afterglow" />);
        expect(picture()).toHaveAttribute('src', '/other-640.jpg');
        expect(picture()).toHaveClass('hidden');
        expect(placeholder()).toHaveAccessibleName('Afterglow');
    });
});
