import { type Month } from './month';
import { dateTimeFormat } from './intl';

/**
 * Calendar date as "YYYY-MM-DD": no time and no time zone, so it never shifts
 * a day. Compares correctly as a string. Components and helpers also take the
 * month and day without their 0 ("2026-9-3") and give dates back padded.
 */
export type DateString = `${number}-${number}-${number}`;

/** A start and an end date; `end` is null while only the start is picked. */
export interface DateRange {
    start: DateString;
    end: DateString | null;
}

const DATE = /^(\d{4})-(\d{1,2})-(\d{1,2})$/;
const MONTH = /^(\d{4})-(\d{1,2})$/;
const pad2 = (n: number) => String(n).padStart(2, '0');

/** Days in a month of the proleptic Gregorian calendar, as Date counts them. */
function monthLength(year: number, month: number): number {
    if (month !== 2) return month === 4 || month === 6 || month === 9 || month === 11 ? 30 : 31;
    return year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28;
}

/**
 * `value` as "YYYY-MM-DD" when it's a day on the calendar, the month and day
 * padded when written without their 0 ("2026-9-3"); null when it isn't one
 * ("2026-02-31", "3 Sep 2026", a number). Components read their date props
 * with it, so a date that isn't one is no date.
 */
export function parseDate(value: unknown): DateString | null {
    if (typeof value !== 'string') return null;
    const m = DATE.exec(value);
    if (!m) return null;
    const month = Number(m[2]);
    const day = Number(m[3]);
    if (month < 1 || month > 12 || day < 1 || day > monthLength(Number(m[1]), month)) return null;
    return `${m[1]}-${pad2(month)}-${pad2(day)}` as DateString;
}

/** Whether `value` is a date written in full, "YYYY-MM-DD". */
export function isDate(value: unknown): value is DateString {
    return typeof value === 'string' && parseDate(value) === value;
}

/** The year, month and day of `date`; a RangeError when it isn't a date. */
function ymd(date: DateString): [number, number, number] {
    const m = DATE.exec(date);
    const [y, month, day] = m ? [Number(m[1]), Number(m[2]), Number(m[3])] : [0, 0, 0];
    if (!m || month < 1 || month > 12 || day < 1 || day > monthLength(y, month))
        throw new RangeError(`Not a date: "${date}"`);
    return [y, month, day];
}

/** `date` written in full ("2026-9-3" is "2026-09-03"); a RangeError when it isn't a date. */
export function toDate(date: DateString): DateString {
    const [y, m, d] = ymd(date);
    return `${String(y).padStart(4, '0')}-${pad2(m)}-${pad2(d)}` as DateString;
}

/** The month `date` is in: "2026-09" for "2026-09-03". */
export function monthOf(date: DateString): Month {
    const [y, m] = ymd(date);
    return `${String(y).padStart(4, '0')}-${pad2(m)}` as Month;
}

/** Days since 1970-01-01; lets date arithmetic be plain integer maths. */
export function dayIndex(date: DateString): number {
    const [y, m, d] = ymd(date);
    return utc(y, m, d).getTime() / 86400000;
}

/** Midnight UTC on a date. Date.UTC would read years 0 to 99 as 1900 to 1999; setUTCFullYear doesn't. */
function utc(year: number, month: number, day: number): Date {
    const date = new Date(0);
    date.setUTCFullYear(year, month - 1, day);
    return date;
}

export function fromDayIndex(index: number): DateString {
    return new Date(index * 86400000).toISOString().slice(0, 10) as DateString;
}

export function addDays(date: DateString, n: number): DateString {
    return fromDayIndex(dayIndex(date) + n);
}

/** The same day n months later, kept within the month (Jan 31 + 1 month is Feb 28 or 29). */
export function addMonthsToDate(date: DateString, n: number): DateString {
    const [y, m, d] = ymd(date);
    const index = y * 12 + m - 1 + n;
    const year = Math.floor(index / 12);
    const month = (((index % 12) + 12) % 12) + 1;
    return `${String(year).padStart(4, '0')}-${pad2(month)}-${pad2(Math.min(d, monthLength(year, month)))}` as DateString;
}

/** Days in `month`; a RangeError when it isn't a month. */
export function daysInMonth(month: Month): number {
    const m = MONTH.exec(month);
    const n = m ? Number(m[2]) : 0;
    if (!m || n < 1 || n > 12) throw new RangeError(`Not a month: "${month}"`);
    return monthLength(Number(m[1]), n);
}

/** 0 for Sunday … 6 for Saturday. */
export function dayOfWeek(date: DateString): number {
    return (((dayIndex(date) + 4) % 7) + 7) % 7; // 1970-01-01 was a Thursday
}

/** A weekday's place (0 … 6) in a week that starts on `first`; both 0 for Sunday … 6. */
export function weekdayPlace(day: number, first: number): number {
    return (((day - first) % 7) + 7) % 7;
}

/** The weekdays (0 for Sunday … 6) of a week that starts on `first`, in order. */
export function weekdayOrder(first: number): number[] {
    return Array.from({ length: 7 }, (_, i) => (first + i) % 7);
}

/** Today in the user's time zone. */
export function today(now: Date = new Date()): DateString {
    return `${String(now.getFullYear()).padStart(4, '0')}-${pad2(now.getMonth() + 1)}-${pad2(now.getDate())}` as DateString;
}

/**
 * The ranges people pick most, up to `today`: label them yourself, e.g. for
 * DateRangePicker's presets. Weeks start on `weekStartsOn` (0 for Sunday): e.g. weekStart(locale).
 */
export function commonRanges(today: DateString, weekStartsOn: number) {
    const day = toDate(today);
    const first: DateString = `${monthOf(day)}-01`;
    return {
        today: { start: day, end: day },
        thisWeek: { start: addDays(day, -weekdayPlace(dayOfWeek(day), weekStartsOn)), end: day },
        last7Days: { start: addDays(day, -6), end: day },
        last30Days: { start: addDays(day, -29), end: day },
        thisMonth: { start: first, end: day },
        lastMonth: { start: addMonthsToDate(first, -1), end: addDays(first, -1) },
        thisYear: { start: `${first.slice(0, 4)}-01-01` as DateString, end: day },
    } satisfies Record<string, DateRange>;
}

/** `value` with both its dates read by parseDate: null when the start isn't a date, an end that isn't one as none. */
export function parseDateRange(value: { start: string; end: string | null } | null | undefined): DateRange | null {
    const start = parseDate(value?.start);
    return start && { start, end: parseDate(value?.end) };
}

/** Days from `from` to `to` (negative if `to` is earlier). */
export function daysBetween(from: DateString, to: DateString): number {
    return dayIndex(to) - dayIndex(from);
}

/** How much of a date to show; `day` is the day and month without the year ("Sep 3"), for dates within the year. */
export type DateStyle = 'day' | 'short' | 'medium' | 'long' | 'full';

const dateFormat = (locale: string, style: DateStyle) =>
    dateTimeFormat(
        locale,
        style === 'day' ? { day: 'numeric', month: 'short', timeZone: 'UTC' } : { dateStyle: style, timeZone: 'UTC' },
    );

/**
 * "Sep 30, 2026" (or the locale's equivalent) by default; `day` is "Sep 30",
 * `short` "9/30/26", `long` "September 30, 2026", `full` adds the weekday.
 */
export function formatDate(date: DateString, locale: string, style: DateStyle = 'medium'): string {
    return plainSpaces(dateFormat(locale, style).format(dayIndex(date) * 86400000));
}

/** Short weekday names for a locale, Sunday first. */
export function weekdayNames(locale: string, style: 'narrow' | 'short' | 'long' = 'short'): string[] {
    const fmt = dateTimeFormat(locale, { weekday: style, timeZone: 'UTC' });
    return Array.from({ length: 7 }, (_, i) => fmt.format(Date.UTC(2023, 0, 1 + i))); // 2023-01-01 was a Sunday
}

// CLDR's first day of the week for the regions where it isn't Monday, for browsers without Intl week info.
const FIRST_DAY = new Map(
    Object.entries({
        0: 'AG AS BD BR BS BT BW BZ CA CO DM DO ET GT GU HK HN ID IL IN IS JM JP KE KH KR LA MH MM MO MT MX MZ NI NP PA PE PH PK PR PT PY SA SG SV TH TT TW UM US VE VI WS YE ZA ZW',
        5: 'MV',
        6: 'AF BH DJ DZ EG IQ IR JO KW LY OM QA SD SY',
    }).flatMap(([day, regions]) => regions.split(' ').map((region) => [region, Number(day)] as const)),
);

/** The first day of the week for a locale: 0 for Sunday, 1 for Monday … 6 for Saturday. */
export function weekStart(locale: string): number {
    try {
        const loc = new Intl.Locale(locale) as Intl.Locale & {
            getWeekInfo?: () => { firstDay: number };
            weekInfo?: { firstDay: number };
        };
        const info = loc.getWeekInfo?.() ?? loc.weekInfo;
        if (info) return info.firstDay % 7; // Intl counts Monday 1 … Sunday 7
        const region = loc.maximize().region ?? '';
        return FIRST_DAY.get(region) ?? 1;
    } catch {
        return 1;
    }
}

/** "Sep 3 – 10, 2026" (or the locale's equivalent), sharing what the two dates have in common. */
export function formatDateRange(
    start: DateString,
    end: DateString,
    locale: string,
    style: Exclude<DateStyle, 'full'> = 'medium',
): string {
    return plainSpaces(dateFormat(locale, style).formatRange(dayIndex(start) * 86400000, dayIndex(end) * 86400000));
}

/**
 * Engines' ICU versions differ in thin and narrow no-break spaces (Node 24
 * writes "5\u2009–\u200912 Oct", Chrome "5 – 12 Oct"). Plain spaces make text
 * rendered on the server match the browser's, so hydration doesn't fail.
 */
export const plainSpaces = (text: string) => text.replace(/[\u2009\u202f]/g, ' ');
