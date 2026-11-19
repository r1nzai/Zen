import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import RangeSlider from './index';

describe('RangeSlider', () => {
    const setup = () => {
        const onValueChange = vi.fn();
        const onValueCommit = vi.fn();
        render(
            <RangeSlider
                label="Amount"
                value={[20, 60]}
                onValueChange={onValueChange}
                onValueCommit={onValueCommit}
                valueText={(v) => `$${v}`}
            />,
        );
        return { onValueChange, onValueCommit };
    };

    it('is a labelled group of two named sliders', () => {
        setup();
        expect(screen.getByRole('group', { name: 'Amount' })).toBeInTheDocument();
        expect(screen.getByRole('slider', { name: 'Minimum' })).toHaveValue('20');
        expect(screen.getByRole('slider', { name: 'Maximum' })).toHaveAttribute('aria-valuetext', '$60');
    });

    it('moves either end, and the ends never cross', () => {
        const { onValueChange } = setup();
        fireEvent.change(screen.getByRole('slider', { name: 'Minimum' }), { target: { value: '35' } });
        expect(onValueChange).toHaveBeenLastCalledWith([35, 60]);
        fireEvent.change(screen.getByRole('slider', { name: 'Minimum' }), { target: { value: '80' } });
        expect(onValueChange).toHaveBeenLastCalledWith([60, 60]);
        fireEvent.change(screen.getByRole('slider', { name: 'Maximum' }), { target: { value: '10' } });
        expect(onValueChange).toHaveBeenLastCalledWith([20, 20]);
    });

    it('reports a move that changes nothing (a thumb held at the other) not at all', () => {
        const { onValueChange } = setup();
        fireEvent.input(screen.getByRole('slider', { name: 'Minimum' }), { target: { value: '70' } });
        fireEvent.input(screen.getByRole('slider', { name: 'Maximum' }), { target: { value: '15' } });
        expect(onValueChange.mock.calls).toEqual([[[60, 60]], [[20, 20]]]);
        render(<RangeSlider label="Met" value={[40, 40]} onValueChange={onValueChange} />);
        onValueChange.mockClear();
        const low = screen.getAllByRole('slider', { name: 'Minimum' })[1];
        fireEvent.keyDown(low, { key: 'ArrowRight' });
        fireEvent.input(low, { target: { value: '41' } });
        expect(onValueChange).not.toHaveBeenCalled();
    });

    describe('commits once let go, and only a change', () => {
        const slider = (name: string) => screen.getByRole('slider', { name });
        const press = (name: string, key: string, to?: number) => {
            fireEvent.keyDown(slider(name), { key });
            if (to !== undefined) fireEvent.input(slider(name), { target: { value: String(to) } });
            fireEvent.keyUp(slider(name), { key });
        };
        const drag = (name: string, ...to: number[]) => {
            fireEvent.pointerDown(slider(name));
            for (const v of to) fireEvent.input(slider(name), { target: { value: String(v) } });
            fireEvent.pointerUp(slider(name));
        };
        const own = () => {
            const onValueCommit = vi.fn();
            render(<RangeSlider label="Amount" defaultValue={[20, 80]} onValueCommit={onValueCommit} />);
            return onValueCommit;
        };

        it('not when tabbing through the thumbs', async () => {
            const onValueCommit = own();
            const user = userEvent.setup();
            await user.tab();
            await user.tab();
            await user.tab();
            expect(onValueCommit).not.toHaveBeenCalled();
        });

        it('not for a press that moves nothing, or a thumb pushed against the other', () => {
            const onValueCommit = own();
            drag('Maximum');
            press('Minimum', 'Shift');
            drag('Minimum', 25, 20);
            expect(onValueCommit).not.toHaveBeenCalled();
            drag('Minimum', 90, 95);
            expect(onValueCommit).toHaveBeenCalledExactlyOnceWith([80, 80]);
            // Met at 80: pushing the low thumb on moves nothing.
            press('Minimum', 'ArrowRight', 81);
            press('Maximum', 'ArrowLeft', 79);
            expect(onValueCommit).toHaveBeenCalledOnce();
        });

        it('once for a drag, and for each key that moves a thumb', () => {
            const onValueCommit = own();
            drag('Maximum', 75, 70, 65);
            expect(onValueCommit.mock.calls).toEqual([[[20, 65]]]);
            press('Minimum', 'ArrowRight', 21);
            expect(onValueCommit).toHaveBeenLastCalledWith([21, 65]);
            // A key held down moves it on and on; let go, the whole move is committed.
            fireEvent.keyDown(slider('Minimum'), { key: 'ArrowRight' });
            fireEvent.input(slider('Minimum'), { target: { value: '22' } });
            fireEvent.keyDown(slider('Minimum'), { key: 'ArrowRight', repeat: true });
            fireEvent.input(slider('Minimum'), { target: { value: '23' } });
            fireEvent.keyUp(slider('Minimum'), { key: 'ArrowRight' });
            expect(onValueCommit.mock.calls).toEqual([[[20, 65]], [[21, 65]], [[23, 65]]]);
        });
    });

    it('thumbs that have met are dragged apart the way the drag goes', () => {
        const onValueChange = vi.fn();
        const onValueCommit = vi.fn();
        render(
            <RangeSlider
                label="Amount"
                defaultValue={[30, 30]}
                onValueChange={onValueChange}
                onValueCommit={onValueCommit}
            />,
        );
        // Whichever thumb the press lands on, left moves the low one…
        for (const pressed of ['Minimum', 'Maximum']) {
            const thumb = screen.getByRole('slider', { name: pressed });
            fireEvent.pointerDown(thumb);
            fireEvent.input(thumb, { target: { value: '25' } });
            fireEvent.input(thumb, { target: { value: '28' } });
            fireEvent.input(thumb, { target: { value: '31' } });
            fireEvent.pointerUp(thumb);
            expect(onValueChange.mock.calls.slice(-3)).toEqual([[[25, 30]], [[28, 30]], [[30, 30]]]);
            expect(onValueCommit).not.toHaveBeenCalled();
        }
        // …and right the high one.
        for (const pressed of ['Minimum', 'Maximum']) {
            const thumb = screen.getByRole('slider', { name: pressed });
            fireEvent.pointerDown(thumb);
            fireEvent.input(thumb, { target: { value: '40' } });
            fireEvent.pointerUp(thumb);
            expect(onValueCommit).toHaveBeenLastCalledWith([30, 40]);
            expect(screen.getByRole('slider', { name: 'Maximum' })).toHaveValue('40');
            fireEvent.pointerDown(screen.getByRole('slider', { name: 'Maximum' }));
            fireEvent.input(screen.getByRole('slider', { name: 'Maximum' }), { target: { value: '30' } });
            fireEvent.pointerUp(screen.getByRole('slider', { name: 'Maximum' }));
        }
        expect(screen.getByRole('slider', { name: 'Minimum' })).toHaveValue('30');
    });
});
