import { fireEvent, render, screen } from '@testing-library/react';

import SeekBar from './index';

describe('SeekBar', () => {
    it('shows the time played and the length, and names the slider', () => {
        render(<SeekBar currentTime={42} duration={187} onSeek={() => {}} />);
        const slider = screen.getByRole('slider', { name: 'Seek' });
        expect(slider).toHaveAttribute('aria-valuetext', '0:42 of 3:07');
        expect(screen.getByText('0:42')).toBeInTheDocument();
        expect(screen.getByText('3:07')).toBeInTheDocument();
    });

    it('can put the times under the bar, after it in the layout', () => {
        const { container } = render(<SeekBar currentTime={42} duration={187} onSeek={() => {}} times="below" />);
        expect(container.firstChild).toHaveAttribute('data-times', 'below');
        expect(screen.getByRole('slider').closest(String.raw`.group\/seek`)).toHaveClass('order-first', 'basis-full');
    });

    it('follows the thumb while dragging, and seeks once let go', () => {
        const onSeek = vi.fn();
        render(<SeekBar currentTime={42} duration={187} onSeek={onSeek} />);
        const slider = screen.getByRole('slider');
        fireEvent.input(slider, { target: { value: '120' } });
        expect(screen.getByText('2:00')).toBeInTheDocument();
        expect(onSeek).not.toHaveBeenCalled();
        fireEvent.change(slider, { target: { value: '120' } });
        expect(onSeek).toHaveBeenCalledWith(120);
    });

    it('seeks 5 seconds with the arrow keys, and stays there until the player catches up', () => {
        const onSeek = vi.fn();
        const { rerender } = render(<SeekBar currentTime={42} duration={187} onSeek={onSeek} />);
        fireEvent.keyDown(screen.getByRole('slider'), { key: 'ArrowRight' });
        expect(onSeek).toHaveBeenLastCalledWith(47);
        expect(screen.getByText('0:47')).toBeInTheDocument();
        fireEvent.keyDown(screen.getByRole('slider'), { key: 'ArrowDown' });
        expect(onSeek).toHaveBeenLastCalledWith(42);
        rerender(<SeekBar currentTime={42.1} duration={187} onSeek={onSeek} />);
        expect(screen.getByText('0:42')).toBeInTheDocument();
    });

    it('leaves arrows with Alt, Ctrl or ⌘ to the browser', () => {
        const onSeek = vi.fn();
        render(<SeekBar currentTime={42} duration={187} onSeek={onSeek} />);
        for (const modifier of ['altKey', 'ctrlKey', 'metaKey']) {
            for (const key of ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown']) {
                expect(fireEvent.keyDown(screen.getByRole('slider'), { key, [modifier]: true })).toBe(true);
            }
        }
        expect(onSeek).not.toHaveBeenCalled();
        expect(screen.getByText('0:42')).toBeInTheDocument();
    });

    it("doesn't snap to whole seconds", () => {
        render(<SeekBar currentTime={42.5} duration={187} onSeek={() => {}} />);
        expect(screen.getByRole('slider')).toHaveAttribute('step', 'any');
        expect(screen.getByRole('slider')).toHaveValue('42.5');
    });

    it('says the time under the pointer over the bar, and none with bubble={false}', () => {
        const box = { left: 100, width: 220 } as DOMRect;
        const { container, rerender } = render(<SeekBar currentTime={42} duration={200} onSeek={() => {}} />);
        const slider = screen.getByRole('slider');
        slider.getBoundingClientRect = () => box;
        // The handle's centre runs from 10px in to 10px short of the end.
        const time = () => container.querySelector('[data-time]')?.getAttribute('data-time');
        fireEvent.pointerMove(slider, { clientX: 210 });
        expect(time()).toBe('1:40');
        fireEvent.pointerMove(slider, { clientX: 900 });
        expect(time()).toBe('3:20');
        fireEvent.input(slider, { target: { value: '60' } });
        expect(time()).toBe('1:00');
        rerender(<SeekBar currentTime={42} duration={200} onSeek={() => {}} bubble={false} />);
        expect(time()).toBeUndefined();
    });

    it('is disabled until the length is known', () => {
        render(<SeekBar currentTime={0} duration={0} onSeek={() => {}} />);
        expect(screen.getByRole('slider')).toBeDisabled();
    });
});
