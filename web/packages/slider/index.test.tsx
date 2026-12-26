import { act, fireEvent, render, screen } from '@testing-library/react';

import Slider from './index';

/** What's drawn under the input. */
const rail = () => screen.getByRole('slider').parentElement!;
const handle = () => rail().querySelector<HTMLElement>('.zen__rail-handle')!;

describe('Slider', () => {
    it('is a native range with a spoken value, filled to the value', () => {
        render(
            <Slider
                aria-label="Hue"
                value={90}
                min={0}
                max={359}
                valueText={(v) => `Hue ${v} degrees`}
                onValueChange={() => {}}
            />,
        );
        const slider = screen.getByRole('slider', { name: 'Hue' });
        expect(slider).toHaveAttribute('aria-valuetext', 'Hue 90 degrees');
        expect(handle().style.translate).toContain('25.069');
        expect(rail().querySelector<HTMLElement>('.zen__rail-fill')!.style.translate).toBe(handle().style.translate);
    });

    it('reports while dragging and on release', () => {
        const onValueChange = vi.fn();
        const onValueCommit = vi.fn();
        render(<Slider aria-label="Glow" value={50} onValueChange={onValueChange} onValueCommit={onValueCommit} />);
        const slider = screen.getByRole('slider');
        fireEvent.input(slider, { target: { value: '60' } });
        expect(onValueChange).toHaveBeenCalledWith(60);
        fireEvent.change(slider, { target: { value: '70' } });
        expect(onValueCommit).toHaveBeenCalledWith(70);
    });

    it('takes a custom track and thumb', () => {
        render(<Slider aria-label="x" value={1} trackBackground="red" thumbColor="blue" onValueChange={() => {}} />);
        expect(rail().style.getPropertyValue('--zen-track')).toBe('red');
        expect(rail().style.getPropertyValue('--zen-thumb')).toBe('blue');
        // The whole track is the owner's: nothing is filled.
        expect(rail().querySelector('.zen__rail-fill')).toBeNull();
    });

    it('is small with size="sm", the same height to grab', () => {
        render(<Slider aria-label="Volume" size="sm" defaultValue={50} />);
        expect(rail()).toHaveAttribute('data-size', 'sm');
        expect(rail()).toHaveClass('h-5');
        expect(screen.getByRole('slider')).toHaveClass('h-full', '[&::-webkit-slider-thumb]:w-3');
    });

    it('takes the field sizes: size="default" is the full one', () => {
        render(<Slider aria-label="Volume" size="default" defaultValue={50} />);
        expect(screen.getByRole('slider')).toHaveClass('[&::-webkit-slider-thumb]:w-5');
    });

    it('puts className and style on its box, the rest on the input', () => {
        const ref = { current: null as HTMLInputElement | null };
        render(<Slider aria-label="x" id="volume" className="w-24" style={{ marginTop: 4 }} ref={ref} />);
        expect(rail()).toHaveClass('zen__slider', 'w-24');
        expect(rail().style.marginTop).toBe('4px');
        expect(ref.current).toBe(screen.getByRole('slider'));
        expect(ref.current).toHaveAttribute('id', 'volume');
    });

    describe('travels', () => {
        const animate = vi.fn();
        beforeEach(() => {
            animate.mockClear();
            HTMLElement.prototype.animate = animate;
        });
        afterEach(() => {
            delete (HTMLElement.prototype as Partial<HTMLElement>).animate;
        });
        const slide = (to: number) => fireEvent.input(screen.getByRole('slider'), { target: { value: String(to) } });

        it('to a value from outside, from a key or a press on the track', () => {
            const { rerender } = render(<Slider aria-label="x" value={20} />);
            expect(animate).not.toHaveBeenCalled();
            rerender(<Slider aria-label="x" value={80} />);
            // The fill and the handle, both from 60% back.
            expect(animate).toHaveBeenCalledTimes(2);
            expect(animate.mock.calls[0][0][0].transform).toContain('-60');
            expect(animate.mock.calls[0][1]).toMatchObject({ composite: 'add' });
        });

        it('but is where the pointer is through a drag', () => {
            render(<Slider aria-label="x" defaultValue={20} />);
            const slider = screen.getByRole('slider');
            fireEvent.pointerDown(slider);
            slide(50);
            expect(animate).toHaveBeenCalledTimes(2);
            fireEvent.pointerMove(slider, { buttons: 1 });
            slide(60);
            slide(70);
            expect(animate).toHaveBeenCalledTimes(2);
            expect(handle().style.translate).toContain('70');
        });

        it('at once with reduced motion', () => {
            document.documentElement.classList.add('reduce-motion');
            const { rerender } = render(<Slider aria-label="x" value={20} />);
            rerender(<Slider aria-label="x" value={80} />);
            document.documentElement.classList.remove('reduce-motion');
            expect(animate).not.toHaveBeenCalled();
        });
    });

    it('stays with the pointer while held, whatever value its owner gives it', () => {
        vi.useFakeTimers();
        const { rerender } = render(<Slider aria-label="x" value={20} />);
        const slider = screen.getByRole('slider');
        fireEvent.pointerDown(slider);
        fireEvent.input(slider, { target: { value: '50' } });
        rerender(<Slider aria-label="x" value={25} />);
        expect(handle().style.translate).toContain('50');
        fireEvent.pointerUp(slider);
        void act(() => vi.runAllTimers());
        expect(handle().style.translate).toContain('25');
        vi.useRealTimers();
    });
});
