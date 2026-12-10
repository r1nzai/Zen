import { fireEvent, render, screen } from '@testing-library/react';

import MonthPicker from './index';

describe('MonthPicker', () => {
    it('is a combobox for its dialog, and says when it is required or invalid', () => {
        render(<MonthPicker aria-label="Start" required aria-invalid locale="en-US" />);
        const trigger = screen.getByRole('combobox', { name: 'Start' });
        expect(trigger).toHaveAttribute('aria-haspopup', 'dialog');
        expect(trigger).toHaveAttribute('aria-expanded', 'false');
        expect(trigger).toHaveAttribute('aria-required', 'true');
        expect(trigger).toHaveAttribute('aria-invalid', 'true');
        expect(document.getElementById(trigger.getAttribute('aria-controls')!)).toHaveAttribute('role', 'dialog');
        fireEvent.keyDown(trigger, { key: 'ArrowDown' });
        expect(trigger).toHaveAttribute('aria-expanded', 'true');
    });

    it('shows the month for the locale', () => {
        render(<MonthPicker aria-label="Start" value="2026-09" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('combobox', { name: 'Start' })).toHaveTextContent('Sep 2026');
    });

    it('shows a month written without its 0; one that isn’t a month is no month', () => {
        const { rerender } = render(
            <MonthPicker aria-label="Start" value="2026-9" onValueChange={() => {}} locale="en-US" />,
        );
        expect(screen.getByRole('combobox', { name: 'Start' })).toHaveTextContent('Sep 2026');
        rerender(<MonthPicker aria-label="Start" value="2026-13" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('combobox', { name: 'Start' })).toHaveTextContent('Pick a month');
    });

    it('picks a month from the grid, in the shown year', () => {
        const onChange = vi.fn();
        render(<MonthPicker aria-label="Start" value="2026-09" onValueChange={onChange} locale="en-US" />);
        fireEvent.click(screen.getByRole('button', { name: 'Next year', hidden: true }));
        fireEvent.click(screen.getByRole('button', { name: 'March 2027', hidden: true }));
        expect(onChange).toHaveBeenCalledWith('2027-03');
    });

    it('marks the chosen month of a year before 1000', () => {
        render(<MonthPicker aria-label="Start" value="0099-09" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('button', { name: /^September/, hidden: true })).toHaveAttribute(
            'aria-pressed',
            'true',
        );
    });

    it('opens without a value on the reader’s year, not UTC’s', () => {
        const tz = process.env.TZ;
        process.env.TZ = 'Pacific/Kiritimati';
        vi.useFakeTimers({ toFake: ['Date'] });
        vi.setSystemTime(new Date('2026-12-31T11:00:00Z'));
        try {
            render(<MonthPicker aria-label="Start" onValueChange={() => {}} locale="en-US" />);
            expect(screen.getByRole('button', { name: 'January 2027', hidden: true })).toBeInTheDocument();
        } finally {
            vi.useRealTimers();
            process.env.TZ = tz;
        }
    });

    it('marks the chosen month and disables months out of range', () => {
        render(
            <MonthPicker
                aria-label="Start"
                value="2026-09"
                onValueChange={() => {}}
                locale="en-US"
                min="2026-06"
                max="2026-10"
            />,
        );
        expect(screen.getByRole('button', { name: 'September 2026', hidden: true })).toHaveAttribute(
            'aria-pressed',
            'true',
        );
        expect(screen.getByRole('button', { name: 'May 2026', hidden: true })).toBeDisabled();
        expect(screen.getByRole('button', { name: 'November 2026', hidden: true })).toBeDisabled();
    });

    it('offers clearing when a month is set', () => {
        const onClear = vi.fn();
        render(
            <MonthPicker
                aria-label="End"
                value="2026-09"
                onValueChange={onClear}
                locale="en-US"
                clearable
                clearLabel="No end"
            />,
        );
        fireEvent.click(screen.getByRole('button', { name: 'No end', hidden: true }));
        expect(onClear).toHaveBeenCalledWith(null);
    });

    it('shows the placeholder without a value', () => {
        render(
            <MonthPicker
                aria-label="End"
                value={null}
                onValueChange={() => {}}
                locale="en-US"
                placeholder="Open-ended"
            />,
        );
        expect(screen.getByRole('combobox', { name: 'End' })).toHaveTextContent('Open-ended');
    });
});
