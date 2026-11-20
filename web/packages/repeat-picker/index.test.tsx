import { fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';

import { nextOccurrences, type Repeat } from '../utils/repeat';
import RepeatPicker from './index';

function Picker({ initial, onChange = () => {} }: { initial: Repeat; onChange?: (r: Repeat) => void }) {
    const [value, setValue] = useState(initial);
    return (
        <RepeatPicker
            value={value}
            onValueChange={(r) => {
                setValue(r);
                onChange(r);
            }}
            locale="en-US"
            start="2026-03-04"
        />
    );
}

describe('RepeatPicker', () => {
    it('says what it means and when it falls next', () => {
        render(<Picker initial={{ every: 1, unit: 'month', day: 5 }} />);
        expect(screen.getByText(/Every month on day 5/)).toHaveTextContent(
            'Next: Mar 5, 2026, Apr 5, 2026, May 5, 2026',
        );
    });

    it('changes how many, ignoring what is not a number', () => {
        const onChange = vi.fn();
        render(<Picker initial={{ every: 1, unit: 'day' }} onChange={onChange} />);
        fireEvent.change(screen.getByRole('textbox', { name: 'How many' }), { target: { value: '3x' } });
        expect(onChange).toHaveBeenLastCalledWith({ every: 3, unit: 'day' });
        expect(screen.getByText(/Every 3 days/)).toBeInTheDocument();
    });

    it.each(['١٢', '۱۲', '१२', '１２'])('reads how many in any script’s digits: %s', (typed) => {
        const onChange = vi.fn();
        render(<Picker initial={{ every: 1, unit: 'day' }} onChange={onChange} />);
        fireEvent.change(screen.getByRole('textbox', { name: 'How many' }), { target: { value: typed } });
        expect(onChange).toHaveBeenLastCalledWith({ every: 12, unit: 'day' });
    });

    it('picks weekdays, keeping at least one', () => {
        const onChange = vi.fn();
        render(<Picker initial={{ every: 1, unit: 'week', weekdays: [3] }} onChange={onChange} />);
        const wed = screen.getByRole('button', { name: 'Wed' });
        expect(wed).toHaveAttribute('aria-pressed', 'true');
        fireEvent.click(wed);
        expect(onChange).not.toHaveBeenCalled();
        fireEvent.click(screen.getByRole('button', { name: 'Fri' }));
        expect(onChange).toHaveBeenLastCalledWith({ every: 1, unit: 'week', weekdays: [3, 5], weekStartsOn: 0 });
        expect(screen.getByText(/Every week on Wed, Fri/)).toBeInTheDocument();
    });

    it('counts weeks from the locale’s first day, and the rule it gives says so', () => {
        const onChange = vi.fn();
        // 2026-11-16 is a Monday; en-GB weeks run Monday to Sunday.
        render(
            <RepeatPicker
                locale="en-GB"
                start="2026-11-16"
                defaultValue={{ every: 2, unit: 'week', weekdays: [1, 0] }}
                onValueChange={onChange}
            />,
        );
        expect(screen.getByText(/Every 2 weeks on Mon, Sun/)).toHaveTextContent(
            'Next: 16 Nov 2026, 22 Nov 2026, 30 Nov 2026',
        );
        fireEvent.click(screen.getByRole('button', { name: 'Wed' }));
        const rule = onChange.mock.lastCall![0];
        expect(rule).toEqual({ every: 2, unit: 'week', weekdays: [1, 0, 3], weekStartsOn: 1 });
        expect(nextOccurrences(rule, '2026-11-16', 3)).toEqual(['2026-11-16', '2026-11-18', '2026-11-22']);
    });

    it('submits the rule it shows, week start and all', () => {
        render(
            <form aria-label="Bill">
                <RepeatPicker
                    name="repeat"
                    locale="en-GB"
                    start="2026-11-16"
                    defaultValue={{ every: 2, unit: 'week', weekdays: [1, 0] }}
                />
            </form>,
        );
        const rule = JSON.parse(
            new FormData(screen.getByRole('form', { name: 'Bill' }) as HTMLFormElement).get('repeat') as string,
        );
        expect(nextOccurrences(rule, '2026-11-16', 3)).toEqual(['2026-11-16', '2026-11-22', '2026-11-30']);
    });

    it('starts a weekly rule on the start date’s weekday, before 1970 too', () => {
        // 1965-03-01 is a Monday.
        render(<RepeatPicker locale="en-US" start="1965-03-01" defaultValue={{ every: 1, unit: 'week' }} />);
        expect(screen.getByRole('button', { name: 'Mon' })).toHaveAttribute('aria-pressed', 'true');
    });
});
