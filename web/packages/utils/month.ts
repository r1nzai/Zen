import { dayIndex } from './date';
import { dateTimeFormat } from './intl';

/**
 * Calendar month as "YYYY-MM". Compares correctly as a string. Components and
 * helpers also take the month without its 0 ("2026-9") and give months back padded.
 */
export type Month = `${number}-${number}`;

const MONTH = /^(\d{4})-(\d{1,2})$/;

/**
 * `value` as "YYYY-MM" when it's a month, padded when written without its 0
 * ("2026-9"); null when it isn't one ("2026-13", "Sep 2026"). Components read
 * their month props with it, so a month that isn't one is no month.
 */
export function parseMonth(value: unknown): Month | null {
    if (typeof value !== 'string') return null;
    const m = MONTH.exec(value);
    const n = m ? Number(m[2]) : 0;
    return m && n >= 1 && n <= 12 ? (`${m[1]}-${String(n).padStart(2, '0')}` as Month) : null;
}

/** Whether `value` is a month written in full, "YYYY-MM". */
export function isMonth(value: unknown): value is Month {
    return typeof value === 'string' && parseMonth(value) === value;
}

/** Months since year 0; lets month arithmetic be plain integer maths. A RangeError when it isn't a month. */
export function monthIndex(month: Month): number {
    const m = parseMonth(month);
    if (!m) throw new RangeError(`Not a month: "${month}"`);
    return Number(m.slice(0, 4)) * 12 + Number(m.slice(5)) - 1;
}

/** `month` written in full ("2026-9" is "2026-09"); a RangeError when it isn't a month. */
export function toMonth(month: Month): Month {
    return fromMonthIndex(monthIndex(month));
}

export function fromMonthIndex(index: number): Month {
    const year = Math.floor(index / 12);
    return `${String(year).padStart(4, '0')}-${String((((index % 12) + 12) % 12) + 1).padStart(2, '0')}` as Month;
}

export function addMonths(month: Month, n: number): Month {
    return fromMonthIndex(monthIndex(month) + n);
}

/** Every month from `from` to `to`, inclusive. Empty if `to` is before `from`. */
export function monthRange(from: Month, to: Month): Month[] {
    const out: Month[] = [];
    for (let i = monthIndex(from); i <= monthIndex(to); i++) out.push(fromMonthIndex(i));
    return out;
}

export function monthsBetween(from: Month, to: Month): number {
    return monthIndex(to) - monthIndex(from);
}

export function currentMonth(now: Date = new Date()): Month {
    return fromMonthIndex(now.getFullYear() * 12 + now.getMonth());
}

/** "Sep 2026" (or the locale's equivalent); "September 2026" with style "long". */
export function formatMonth(month: Month, locale: string, style: 'short' | 'long' = 'short'): string {
    return dateTimeFormat(locale, { month: style, year: 'numeric', timeZone: 'UTC' }).format(
        dayIndex(`${toMonth(month)}-01`) * 86400000,
    );
}

/** Short month names for a locale, January first. */
export function monthNames(locale: string): string[] {
    const fmt = dateTimeFormat(locale, { month: 'short', timeZone: 'UTC' });
    return Array.from({ length: 12 }, (_, i) => fmt.format(Date.UTC(2000, i, 1)));
}
