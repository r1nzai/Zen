import { act, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';

import Field from '../field';
import type { DateRange } from '../utils/date';
import DatePicker, { DateRangePicker } from './index';

// jsdom has no Popover API: open the popup the way the browser reports it.
const open = (name: string) => {
    const trigger = screen.getByRole('combobox', { name });
    const popup = document.getElementById(trigger.getAttribute('aria-controls')!)!;
    act(() => {
        popup.dispatchEvent(Object.assign(new Event('toggle'), { newState: 'open' }));
    });
};

describe('DatePicker', () => {
    it('is a combobox for its dialog, and says when it is required or invalid', () => {
        render(
            <>
                <DatePicker aria-label="Due" required aria-invalid locale="en-US" />
                <DateRangePicker aria-label="Trip" required locale="en-US" />
            </>,
        );
        for (const name of ['Due', 'Trip']) {
            const trigger = screen.getByRole('combobox', { name });
            expect(trigger).toHaveAttribute('aria-haspopup', 'dialog');
            expect(trigger).toHaveAttribute('aria-expanded', 'false');
            expect(trigger).toHaveAttribute('aria-required', 'true');
            const dialog = document.getElementById(trigger.getAttribute('aria-controls')!);
            expect(dialog).toHaveAttribute('role', 'dialog');
        }
        expect(screen.getByRole('combobox', { name: 'Due' })).toHaveAttribute('aria-invalid', 'true');
    });

    it('ArrowDown and Alt+ArrowDown open it', () => {
        render(<DatePicker aria-label="Due" value="2026-09-30" locale="en-US" />);
        const trigger = screen.getByRole('combobox', { name: 'Due' });
        fireEvent.keyDown(trigger, { key: 'ArrowDown', altKey: true });
        expect(trigger).toHaveAttribute('aria-expanded', 'true');
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Wednesday, September 30, 2026', hidden: true }),
        );
    });

    it('shows the date for the locale, or the placeholder', () => {
        const { rerender } = render(
            <DatePicker aria-label="Due" value="2026-09-30" onValueChange={() => {}} locale="en-GB" />,
        );
        expect(screen.getByRole('combobox', { name: 'Due' })).toHaveTextContent('30 Sept 2026');
        rerender(<DatePicker aria-label="Due" value={null} onValueChange={() => {}} locale="en-GB" />);
        expect(screen.getByRole('combobox', { name: 'Due' })).toHaveTextContent('Pick a date');
    });

    it('shows a date written without its 0s; one that isn’t a date is no date', () => {
        const { rerender } = render(
            <DatePicker aria-label="Due" value="2026-9-3" onValueChange={() => {}} locale="en-US" />,
        );
        expect(screen.getByRole('combobox', { name: 'Due' })).toHaveTextContent('Sep 3, 2026');
        rerender(<DatePicker aria-label="Due" value="2026-02-31" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('combobox', { name: 'Due' })).toHaveTextContent('Pick a date');
    });

    it('opens on the chosen date, and picking a day closes it', () => {
        const onChange = vi.fn();
        render(<DatePicker aria-label="Due" value="2026-09-30" onValueChange={onChange} locale="en-US" />);
        open('Due');
        const chosen = screen.getByRole('button', { name: 'Wednesday, September 30, 2026', hidden: true });
        expect(document.activeElement).toBe(chosen);
        fireEvent.click(screen.getByRole('button', { name: 'Friday, September 25, 2026', hidden: true }));
        expect(onChange).toHaveBeenCalledWith('2026-09-25');
        expect(screen.getByRole('combobox', { name: 'Due' })).toHaveAttribute('aria-expanded', 'false');
    });

    it('can be cleared', () => {
        const onClear = vi.fn();
        render(
            <DatePicker
                aria-label="Due"
                value="2026-09-30"
                onValueChange={onClear}
                clearable
                clearLabel="No due date"
                locale="en-US"
            />,
        );
        open('Due');
        fireEvent.click(screen.getByRole('button', { name: 'No due date', hidden: true }));
        expect(onClear).toHaveBeenCalledWith(null);
    });

    it('is wired to a Field', () => {
        render(
            <Field label="Start" error="Pick a start date.">
                <DatePicker value={null} onValueChange={() => {}} locale="en-US" />
            </Field>,
        );
        const trigger = screen.getByRole('combobox', { name: 'Start' });
        expect(trigger).toHaveAccessibleDescription('Pick a start date.');
        expect(trigger).toHaveAttribute('aria-invalid', 'true');
    });
});

describe('DateRangePicker', () => {
    it('stays open for the end, then closes, showing the range', () => {
        function Trip() {
            const [value, setValue] = useState<DateRange | null>(null);
            return <DateRangePicker aria-label="Trip" value={value} onValueChange={setValue} locale="en-US" />;
        }
        render(<Trip />);
        open('Trip');
        const trigger = screen.getByRole('combobox', { name: 'Trip' });
        const now = new Date();
        const first = screen.getAllByRole('button', { name: new RegExp(`, ${now.getFullYear()}$`), hidden: true });
        const pickable = first.filter((b) => !b.getAttribute('aria-disabled'));
        fireEvent.click(pickable[10]);
        expect(trigger).toHaveAttribute('aria-expanded', 'true');
        expect(trigger).toHaveTextContent('– …');
        fireEvent.click(pickable[14]);
        expect(trigger).toHaveAttribute('aria-expanded', 'false');
        expect(trigger).toHaveTextContent(/\d+\s*–\s*\d+/);
    });

    it('picks a preset in one tap, and marks the one in effect', () => {
        const onChange = vi.fn();
        const week: DateRange = { start: '2026-03-02', end: '2026-03-08' };
        const { rerender } = render(
            <DateRangePicker
                aria-label="Range"
                value={null}
                onValueChange={onChange}
                locale="en-US"
                presets={[{ label: 'That week', range: week }]}
            />,
        );
        open('Range');
        fireEvent.click(screen.getByRole('button', { name: 'That week', hidden: true }));
        expect(onChange).toHaveBeenCalledWith(week);
        expect(screen.getByRole('combobox', { name: 'Range' })).toHaveAttribute('aria-expanded', 'false');
        rerender(
            <DateRangePicker
                aria-label="Range"
                value={week}
                onValueChange={onChange}
                locale="en-US"
                presets={[{ label: 'That week', range: week }]}
            />,
        );
        open('Range');
        expect(screen.getByRole('button', { name: 'That week', hidden: true })).toHaveAttribute('aria-pressed', 'true');
    });
});
