import { fireEvent, render, screen } from '@testing-library/react';
import { act, type ReactElement, useState } from 'react';
import { hydrateRoot } from 'react-dom/client';
import { renderToString } from 'react-dom/server';

import type { DateRange } from '../utils/date';
import Calendar from './index';

const day = (label: RegExp | string) => screen.getByRole('button', { name: label });

describe('Calendar', () => {
    it('shows the month of the chosen date, marks it, and starts weeks on the locale’s first day', () => {
        render(<Calendar value="2026-09-30" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('grid', { name: 'September 2026' })).toBeInTheDocument();
        expect(day('Wednesday, September 30, 2026')).toHaveAttribute('aria-pressed', 'true');
        expect(screen.getAllByRole('columnheader')[0]).toHaveAttribute('abbr', 'Sunday');
        render(<Calendar value="2026-09-30" onValueChange={() => {}} locale="en-GB" />);
        expect(screen.getAllByRole('columnheader')[7]).toHaveAttribute('abbr', 'Monday');
    });

    it('takes a date written without its 0s; one that isn’t a date is no date', () => {
        const first = render(<Calendar value="2026-9-3" min="2026-9-2" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('grid', { name: 'September 2026' })).toBeInTheDocument();
        expect(day('Thursday, September 3, 2026')).toHaveAttribute('aria-pressed', 'true');
        expect(day('Tuesday, September 1, 2026')).toHaveAttribute('aria-disabled', 'true');
        first.unmount();
        render(<Calendar value="2026-02-31" defaultMonth="2026-2" onValueChange={() => {}} locale="en-US" />);
        expect(screen.getByRole('grid', { name: 'February 2026' })).toBeInTheDocument();
        expect(screen.getByRole('grid', { name: 'February 2026' }).querySelector('[aria-pressed="true"]')).toBeNull();
        render(
            <Calendar
                mode="range"
                value={{ start: '2026-10-5', end: '2026-10-7' }}
                onValueChange={() => {}}
                locale="en-US"
            />,
        );
        expect(day('Tuesday, October 6, 2026').closest('[role=gridcell]')).toHaveAttribute('aria-selected', 'true');
    });

    it('lays out months before 1970 from the week start', () => {
        render(<Calendar defaultMonth="1965-01" locale="en-US" weekStartsOn={6} />);
        // 1 January 1965 was a Friday: the last day of the first Saturday-first week.
        const firstWeek = screen.getByRole('grid', { name: 'January 1965' }).querySelectorAll('tbody tr')[0];
        expect([...firstWeek.querySelectorAll('button')].map((b) => b.textContent)).toEqual([
            '26',
            '27',
            '28',
            '29',
            '30',
            '31',
            '1',
        ]);
        expect(day('Friday, January 1, 1965')).toBeInTheDocument();
    });

    it('picks a day', () => {
        const onChange = vi.fn();
        render(<Calendar value="2026-09-30" onValueChange={onChange} locale="en-US" />);
        fireEvent.click(day('Monday, September 14, 2026'));
        expect(onChange).toHaveBeenCalledWith('2026-09-14');
    });

    it('has one tab stop, moved by the keyboard across months', () => {
        render(<Calendar value="2026-09-30" onValueChange={() => {}} locale="en-US" />);
        const chosen = day('Wednesday, September 30, 2026');
        expect(chosen).toHaveAttribute('tabindex', '0');
        chosen.focus();
        fireEvent.keyDown(chosen, { key: 'ArrowRight' });
        expect(screen.getByRole('grid', { name: 'October 2026' })).toBeInTheDocument();
        expect(document.activeElement).toBe(day('Thursday, October 1, 2026'));
        fireEvent.keyDown(document.activeElement!, { key: 'ArrowDown' });
        expect(document.activeElement).toBe(day('Thursday, October 8, 2026'));
        fireEvent.keyDown(document.activeElement!, { key: 'Home' });
        expect(document.activeElement).toBe(day('Sunday, October 4, 2026'));
        fireEvent.keyDown(document.activeElement!, { key: 'PageUp', shiftKey: true });
        expect(document.activeElement).toBe(day('Saturday, October 4, 2025'));
    });

    it('leaves keys held with Alt, Ctrl or Meta to the browser (Alt+Left is Back); Shift+Page Up is a year', () => {
        render(<Calendar defaultValue="2026-10-06" locale="en-US" />);
        const chosen = day('Tuesday, October 6, 2026');
        chosen.focus();
        for (const [key, modifier] of [
            ['ArrowLeft', 'altKey'],
            ['ArrowRight', 'metaKey'],
            ['PageUp', 'ctrlKey'],
            ['Home', 'ctrlKey'],
            ['ArrowDown', 'altKey'],
        ]) {
            const press = new KeyboardEvent('keydown', { key, [modifier]: true, bubbles: true, cancelable: true });
            chosen.dispatchEvent(press);
            expect(press.defaultPrevented).toBe(false);
            expect(document.activeElement).toBe(chosen);
        }
        expect(fireEvent.keyDown(chosen, { key: 'PageUp', shiftKey: true })).toBe(false);
        expect(document.activeElement).toBe(day('Monday, October 6, 2025'));
    });

    it('a day clicked outside the month keeps the tab stop, and the arrows step from it', () => {
        const onChange = vi.fn();
        render(<Calendar locale="en-US" defaultMonth="2026-11" onValueChange={onChange} />);
        const dec3 = day('Thursday, December 3, 2026');
        dec3.focus();
        fireEvent.click(dec3);
        expect(onChange).toHaveBeenLastCalledWith('2026-12-03');
        expect(dec3).toHaveAttribute('tabindex', '0');
        fireEvent.keyDown(dec3, { key: 'ArrowRight' });
        expect(screen.getByRole('grid', { name: 'December 2026' })).toBeInTheDocument();
        expect(document.activeElement).toBe(day('Friday, December 4, 2026'));
    });

    it('the arrows change month; blocked days can’t be picked', () => {
        const onChange = vi.fn();
        render(
            <Calendar
                value={null}
                onValueChange={onChange}
                locale="en-US"
                defaultMonth="2026-09"
                min="2026-09-10"
                isDisabled={(d) => d === '2026-10-02'}
            />,
        );
        fireEvent.click(day('Tuesday, September 1, 2026'));
        expect(day('Tuesday, September 1, 2026')).toHaveAttribute('aria-disabled', 'true');
        fireEvent.click(screen.getByRole('button', { name: 'Next month' }));
        fireEvent.click(day('Friday, October 2, 2026'));
        expect(onChange).not.toHaveBeenCalled();
    });

    it('the title jumps to another month and year', () => {
        render(<Calendar value="2026-09-30" onValueChange={() => {}} locale="en-US" />);
        fireEvent.click(screen.getByRole('button', { name: /September 2026, choose month and year/ }));
        fireEvent.click(screen.getByRole('button', { name: 'Previous year' }));
        fireEvent.click(screen.getByRole('button', { name: 'March 2025' }));
        expect(screen.getByRole('grid', { name: 'March 2025' })).toBeInTheDocument();
    });

    it('the month grid of a year before 1000 marks the shown month', () => {
        render(<Calendar value="0099-09-30" onValueChange={() => {}} locale="en-US" />);
        fireEvent.click(screen.getByRole('button', { name: /choose month and year/ }));
        expect(screen.getByRole('button', { name: /^September/ })).toHaveAttribute('aria-pressed', 'true');
    });

    it('range: a start, then an end (either way round), with the days between selected', () => {
        const onChange = vi.fn();
        function Range() {
            const [value, setValue] = useState<DateRange | null>(null);
            return (
                <Calendar
                    mode="range"
                    value={value}
                    onValueChange={(r) => {
                        setValue(r);
                        onChange(r);
                    }}
                    locale="en-US"
                    defaultMonth="2026-09"
                />
            );
        }
        render(<Range />);
        fireEvent.click(day('Thursday, September 10, 2026'));
        expect(onChange).toHaveBeenLastCalledWith({ start: '2026-09-10', end: null });
        fireEvent.click(day('Saturday, September 5, 2026'));
        expect(onChange).toHaveBeenLastCalledWith({ start: '2026-09-05', end: '2026-09-10' });
        expect(day('Monday, September 7, 2026').closest('td')).toHaveAttribute('aria-selected', 'true');
        expect(day('Friday, September 11, 2026').closest('td')).not.toHaveAttribute('aria-selected');
        fireEvent.click(day('Tuesday, September 15, 2026'));
        expect(onChange).toHaveBeenLastCalledWith({ start: '2026-09-15', end: null });
    });

    it('several months show side by side', () => {
        render(
            <Calendar
                mode="range"
                months={2}
                value={null}
                onValueChange={() => {}}
                locale="en-US"
                defaultMonth="2026-12"
            />,
        );
        expect(screen.getByRole('grid', { name: 'December 2026' })).toBeInTheDocument();
        expect(screen.getByRole('grid', { name: 'January 2027' })).toBeInTheDocument();
    });
});

describe('Calendar rendered on the server', () => {
    // The server's clock and the reader's, at the same instant, in other time zones.
    async function hydrate(calendar: ReactElement, server: Date, reader: Date) {
        vi.useFakeTimers({ toFake: ['Date'] });
        vi.setSystemTime(server);
        const html = renderToString(calendar);
        vi.setSystemTime(reader);
        const container = document.createElement('div');
        container.innerHTML = html;
        document.body.append(container);
        const errors: unknown[] = [];
        const consoleError = vi.spyOn(console, 'error').mockImplementation((...args) => errors.push(args[0]));
        try {
            await act(async () => {
                hydrateRoot(container, calendar, { onRecoverableError: (e) => errors.push(e) });
            });
        } finally {
            consoleError.mockRestore();
            vi.useRealTimers();
        }
        const stops = [...container.querySelectorAll<HTMLElement>('[data-date][tabindex="0"]')].map(
            (b) => b.dataset.date,
        );
        return { container, errors, stops };
    }

    afterEach(() => {
        document.body.innerHTML = '';
    });

    it('hydrates without a value when the server is already in the next month, then shows the reader’s', async () => {
        const { container, errors, stops } = await hydrate(
            <Calendar locale="en-US" />,
            new Date(2026, 11, 1, 0, 30),
            new Date(2026, 10, 30, 19, 30),
        );
        expect(errors).toEqual([]);
        expect(container.querySelector('[role="grid"]')).toHaveAttribute('aria-label', 'November 2026');
        expect(stops).toEqual(['2026-11-30']);
        expect(container.querySelector('[aria-current="date"]')).toHaveAttribute('data-date', '2026-11-30');
    });

    it('puts the one tab stop on the reader’s today once hydrated', async () => {
        const server = new Date(2026, 10, 18, 0, 30);
        const reader = new Date(2026, 10, 17, 19, 30);
        const today = await hydrate(<Calendar locale="en-US" />, server, reader);
        expect(today.errors).toEqual([]);
        expect(today.stops).toEqual(['2026-11-17']);
        // In another month, on the same day of it.
        const september = await hydrate(<Calendar locale="en-US" defaultMonth="2026-09" />, server, reader);
        expect(september.errors).toEqual([]);
        expect(september.stops).toEqual(['2026-09-17']);
    });
});
