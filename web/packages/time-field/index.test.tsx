import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';

import TimeField, { type TimeString } from './index';

const part = (name: string) => screen.getByRole('spinbutton', { name });
const key = (name: string, k: string) => fireEvent.keyDown(part(name), { key: k });

describe('TimeField', () => {
    it('shows the parts in the locale’s order, with AM/PM where it uses a 12-hour clock', () => {
        render(<TimeField aria-label="Starts" defaultValue="15:05" locale="en-US" />);
        expect(screen.getByRole('group', { name: 'Starts' })).toHaveTextContent(/^3:05\sPM$/);
        expect(part('AM/PM')).toHaveTextContent('PM');
        render(<TimeField aria-label="Ends" defaultValue="15:05" locale="en-GB" />);
        expect(screen.getByRole('group', { name: 'Ends' })).toHaveTextContent('15:05');
    });

    it('takes a time written without the hour’s 0; one that isn’t a time is no time', () => {
        render(<TimeField aria-label="Starts" value="9:30" locale="en-US" />);
        expect(screen.getByRole('group', { name: 'Starts' })).toHaveTextContent(/^9:30\sAM$/);
        render(<TimeField aria-label="Ends" value="9:30" locale="en-GB" />);
        expect(screen.getByRole('group', { name: 'Ends' })).toHaveTextContent('09:30');
        render(<TimeField aria-label="Never" value="25:99" locale="en-US" />);
        expect(
            within(screen.getByRole('group', { name: 'Never' })).getByRole('spinbutton', { name: 'Hour' }),
        ).not.toHaveAttribute('aria-valuenow');
    });

    it('typing digits fills a part and moves on when it is full', () => {
        const onValueChange = vi.fn();
        render(<TimeField aria-label="Starts" locale="en-GB" onValueChange={onValueChange} />);
        part('Hour').focus();
        key('Hour', '1');
        expect(part('Hour')).toHaveFocus();
        key('Hour', '4');
        expect(part('Minute')).toHaveFocus();
        key('Minute', '7');
        expect(onValueChange).toHaveBeenLastCalledWith('14:07');
    });

    it('is null until every part is set', () => {
        const onValueChange = vi.fn();
        render(<TimeField aria-label="Starts" locale="en-US" onValueChange={onValueChange} />);
        key('Hour', '9');
        key('Minute', '3');
        key('Minute', '0');
        expect(onValueChange).not.toHaveBeenCalled();
        key('AM/PM', 'p');
        expect(onValueChange).toHaveBeenLastCalledWith('21:30');
    });

    it('arrow keys step and wrap; minutes by `step`', () => {
        render(<TimeField aria-label="Starts" defaultValue="23:07" step={5} locale="en-GB" />);
        key('Hour', 'ArrowUp');
        expect(part('Hour')).toHaveTextContent('00');
        key('Minute', 'ArrowDown');
        expect(part('Minute')).toHaveTextContent('05');
        key('Minute', 'ArrowUp');
        expect(part('Minute')).toHaveTextContent('10');
    });

    it('Backspace clears a part, and the value with it', () => {
        const onValueChange = vi.fn();
        render(<TimeField aria-label="Starts" defaultValue="10:30" locale="en-GB" onValueChange={onValueChange} />);
        key('Minute', 'Backspace');
        expect(part('Minute')).toHaveTextContent('––');
        expect(onValueChange).toHaveBeenLastCalledWith(null);
    });

    it('←→ move between parts', () => {
        render(<TimeField aria-label="Starts" locale="en-GB" />);
        part('Hour').focus();
        key('Hour', 'ArrowRight');
        expect(part('Minute')).toHaveFocus();
        key('Minute', 'ArrowLeft');
        expect(part('Hour')).toHaveFocus();
    });

    it('leaves keys held with Ctrl, ⌘ or Alt to the browser', () => {
        const onValueChange = vi.fn();
        render(<TimeField aria-label="Starts" defaultValue="09:30" locale="en-US" onValueChange={onValueChange} />);
        // fireEvent gives false when the key's default was prevented.
        expect(fireEvent.keyDown(part('AM/PM'), { key: 'p', ctrlKey: true })).toBe(true);
        expect(fireEvent.keyDown(part('Hour'), { key: '1', metaKey: true })).toBe(true);
        expect(fireEvent.keyDown(part('Minute'), { key: 'ArrowUp', altKey: true })).toBe(true);
        expect(fireEvent.keyDown(part('Minute'), { key: 'ArrowLeft', altKey: true })).toBe(true);
        expect(fireEvent.keyDown(part('Hour'), { key: 'Backspace', ctrlKey: true })).toBe(true);
        expect(onValueChange).not.toHaveBeenCalled();
        expect(screen.getByRole('group', { name: 'Starts' })).toHaveTextContent(/^9:30\sAM$/);
    });

    it('shows a time set from outside, even after a part was cleared', () => {
        function Owner() {
            const [time, setTime] = useState<TimeString | null>('09:30');
            return (
                <>
                    <TimeField aria-label="Starts" locale="en-GB" value={time} onValueChange={setTime} />
                    <button onClick={() => setTime('18:45')}>Evening</button>
                </>
            );
        }
        render(<Owner />);
        key('Hour', 'Backspace');
        expect(screen.getByRole('group', { name: 'Starts' })).toHaveTextContent('––:30');
        fireEvent.click(screen.getByRole('button', { name: 'Evening' }));
        expect(screen.getByRole('group', { name: 'Starts' })).toHaveTextContent('18:45');
    });

    it('a form reset shows the first time again, whatever parts were cleared or typed', () => {
        render(
            <form data-testid="form">
                <TimeField aria-label="Starts" name="starts" defaultValue="09:30" locale="en-GB" />
                <TimeField aria-label="Ends" name="ends" locale="en-GB" />
            </form>,
        );
        const form = screen.getByTestId('form') as HTMLFormElement;
        const starts = screen.getByRole('group', { name: 'Starts' });
        const ends = screen.getByRole('group', { name: 'Ends' });
        fireEvent.keyDown(within(starts).getByRole('spinbutton', { name: 'Hour' }), { key: 'Backspace' });
        fireEvent.keyDown(within(ends).getByRole('spinbutton', { name: 'Hour' }), { key: '9' });
        expect(starts).toHaveTextContent('––:30');
        expect(ends).toHaveTextContent('09:––');
        act(() => form.reset());
        expect(starts).toHaveTextContent('09:30');
        expect(new FormData(form).get('starts')).toBe('09:30');
        expect(ends).toHaveTextContent('––:––');
    });

    it('submits "HH:MM" with a form', () => {
        render(
            <form data-testid="form">
                <TimeField aria-label="Starts" name="starts" defaultValue="08:15" />
            </form>,
        );
        expect(new FormData(screen.getByTestId('form') as HTMLFormElement).get('starts')).toBe('08:15');
    });
});
