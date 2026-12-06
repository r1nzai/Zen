import { ENGLISH, type Messages } from './messages';
import { addMonths, monthsBetween } from './month';
import {
    addDays,
    addMonthsToDate,
    type DateString,
    dayOfWeek,
    daysBetween,
    daysInMonth,
    formatDate,
    monthOf,
    toDate,
    weekdayNames,
    weekdayOrder,
    weekdayPlace,
} from './date';
import { listFormat } from './intl';

/**
 * How often something comes round: every `every` days, weeks, months or
 * years. Weekly can name `weekdays` (0 for Sunday … 6); monthly a `day` of the
 * month (-1 for the last). Otherwise it falls on the start date's.
 */
export interface Repeat {
    every: number;
    unit: 'day' | 'week' | 'month' | 'year';
    weekdays?: number[];
    day?: number;
    /**
     * Weekly: the day its weeks start on (0 for Sunday … 6), which decides the
     * weeks `every` counts, e.g. whether a Sunday is in a Monday's week, and the
     * order describeRepeat lists the days in. Sunday if not named; RepeatPicker
     * names its own.
     */
    weekStartsOn?: number;
}

/** "Every 2 weeks on Mon, Thu", "Every month on day 5", "Every year on Sep 3" (from `start`). */
/** In `messages`' words (English unless you pass a LocaleProvider's, e.g. from useMessages). */
export function describeRepeat(
    repeat: Repeat,
    locale: string,
    start?: DateString,
    messages: Messages = ENGLISH,
): string {
    const m = messages;
    const { every, unit } = repeat;
    const what = m.repeatEvery(every, m.repeatUnit(unit, every));
    if (unit === 'week' && repeat.weekdays?.length) {
        const names = weekdayNames(locale);
        const chosen = new Set(repeat.weekdays);
        const days = weekdayOrder(repeat.weekStartsOn ?? 0)
            .filter((d) => chosen.has(d))
            .map((d) => names[d]);
        return m.repeatOn(what, listFormat(locale, { style: 'short', type: 'unit' }).format(days));
    }
    if (unit === 'month' && repeat.day !== undefined) {
        return m.repeatOn(what, repeat.day === -1 ? m.repeatLastDay : m.repeatDay(repeat.day));
    }
    if (unit === 'year' && start) return m.repeatOn(what, formatDate(start, locale, 'day'));
    return what;
}

/** The next `count` dates it falls on, from `start` (which sets the cycle) onwards, not before `from`. */
export function nextOccurrences(
    repeat: Repeat,
    startDate: DateString,
    count: number,
    fromDate: DateString = startDate,
): DateString[] {
    // Written in full, so they compare as strings.
    const start = toDate(startDate);
    const from = toDate(fromDate);
    const out: DateString[] = [];
    const every = Math.max(1, Math.floor(repeat.every));
    // From the cycle just before `from`, and bounded, so a far `from` is quick and nothing loops forever.
    const first = Math.max(0, Math.floor(unitsBetween(repeat.unit, start, from) / every) - 1);
    for (let cycle = first; out.length < count && cycle < first + count + 2; cycle++) {
        for (const date of inCycle(repeat, start, cycle * every)) {
            if (date >= start && date >= from && out.length < count) out.push(date);
        }
    }
    return out;
}

function unitsBetween(unit: Repeat['unit'], from: DateString, to: DateString): number {
    if (unit === 'day') return daysBetween(from, to);
    if (unit === 'week') return Math.floor(daysBetween(from, to) / 7);
    const months = monthsBetween(monthOf(from), monthOf(to));
    return unit === 'month' ? months : Math.floor(months / 12);
}

/** The dates in the cycle `n` units after the start's, in order. */
function inCycle(repeat: Repeat, start: DateString, n: number): DateString[] {
    switch (repeat.unit) {
        case 'day':
            return [addDays(start, n)];
        case 'week': {
            const first = repeat.weekStartsOn ?? 0;
            const days = repeat.weekdays?.length ? [...new Set(repeat.weekdays)] : [dayOfWeek(start)];
            // From the first day of the start's week.
            const week = addDays(start, -weekdayPlace(dayOfWeek(start), first) + n * 7);
            return days
                .map((d) => weekdayPlace(d, first))
                .sort((a, b) => a - b)
                .map((d) => addDays(week, d));
        }
        case 'month': {
            const month = addMonths(monthOf(start), n);
            const last = daysInMonth(month);
            const want = repeat.day ?? Number(start.slice(8));
            const day = want === -1 ? last : Math.min(want, last);
            return [`${month}-${String(day).padStart(2, '0')}` as DateString];
        }
        case 'year':
            return [addMonthsToDate(start, n * 12)];
    }
}
