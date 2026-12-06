import {
    addDays,
    addMonthsToDate,
    commonRanges,
    dayIndex,
    dayOfWeek,
    daysBetween,
    daysInMonth,
    formatDate,
    formatDateRange,
    fromDayIndex,
    isDate,
    parseDate,
    today,
    weekdayNames,
    weekdayOrder,
    weekdayPlace,
    weekStart,
} from './date';

describe('date helpers', () => {
    it('validates real dates only', () => {
        expect(isDate('2026-09-30')).toBe(true);
        expect(isDate('2028-02-29')).toBe(true);
        expect(isDate('2026-02-29')).toBe(false);
        expect(isDate('2026-13-01')).toBe(false);
        expect(isDate('30/09/2026')).toBe(false);
    });

    it('reads a date, padding a month or day written without its 0; anything else is no date', () => {
        expect(parseDate('2026-09-03')).toBe('2026-09-03');
        expect(parseDate('2026-9-3')).toBe('2026-09-03');
        expect(parseDate('2028-2-29')).toBe('2028-02-29');
        for (const notADate of [
            '2026-02-31',
            '2026-13-01',
            '2026-00-10',
            '2026-09-00',
            '26-9-3',
            '2026-09',
            '2026-09-03T10:00',
            '',
            ' 2026-09-03',
            null,
            20260903,
        ])
            expect(parseDate(notADate)).toBeNull();
    });

    it('formats and counts with a date written without its 0s, and refuses one that isn’t a date', () => {
        expect(formatDate('2026-9-3', 'en-US')).toBe('Sep 3, 2026');
        expect(addDays('2026-9-30', 1)).toBe('2026-10-01');
        expect(() => formatDate('2026-02-31', 'en-US')).toThrow(new RangeError('Not a date: "2026-02-31"'));
        expect(() => addDays('2026-02-31', 1)).toThrow(RangeError);
        expect(() => dayOfWeek('2026-13-01')).toThrow(RangeError);
    });

    it('adds days across months, years and leap days', () => {
        expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
        expect(addDays('2028-03-01', -1)).toBe('2028-02-29');
        expect(daysBetween('2026-01-01', '2027-01-01')).toBe(365);
    });

    it('adds months, keeping the day within the month', () => {
        expect(addMonthsToDate('2026-01-31', 1)).toBe('2026-02-28');
        expect(addMonthsToDate('2028-01-31', 1)).toBe('2028-02-29');
        expect(addMonthsToDate('2026-03-15', -12)).toBe('2025-03-15');
        expect(addMonthsToDate('2026-11-30', 2)).toBe('2027-01-30');
        expect(daysInMonth('2026-02')).toBe(28);
    });

    it('knows the weekday', () => {
        expect(dayOfWeek('2026-09-30')).toBe(3); // Wednesday
        expect(dayOfWeek('1970-01-01')).toBe(4);
        expect(dayOfWeek('1969-12-28')).toBe(0);
        // Before 1970 too.
        expect(dayOfWeek('1969-12-27')).toBe(6);
        expect(dayOfWeek('1965-03-01')).toBe(1);
        expect(dayOfWeek('1950-06-15')).toBe(4);
    });

    it('counts years 0 to 99 as themselves, not as 1900 to 1999', () => {
        expect(dayIndex('0050-03-01')).toBe(-701206);
        expect(fromDayIndex(-701206)).toBe('0050-03-01');
        expect(addDays('0050-03-01', 1)).toBe('0050-03-02');
        expect(addDays('0100-01-01', -1)).toBe('0099-12-31');
        expect(daysBetween('0099-12-31', '0100-01-01')).toBe(1);
        // Year 0 is a leap year; 1900 isn't.
        expect(daysInMonth('0000-02')).toBe(29);
        expect(isDate('0000-02-29')).toBe(true);
        expect(dayOfWeek('0001-01-01')).toBe(1);
        expect(dayOfWeek('0050-03-01')).toBe(2);
        expect(formatDate('0050-03-01', 'en-US', 'full')).toBe('Tuesday, March 1, 50');
    });

    it('today is the local date', () => {
        expect(today(new Date(2026, 8, 30, 23, 59))).toBe('2026-09-30');
    });

    it('formats for the locale, never shifting the day', () => {
        expect(formatDate('2026-09-30', 'en-US')).toBe('Sep 30, 2026');
        expect(formatDate('2026-09-30', 'en-GB', 'long')).toBe('30 September 2026');
        expect(formatDate('2026-09-03', 'en-US', 'day')).toBe('Sep 3');
        expect(formatDateRange('2026-09-03', '2026-10-10', 'en-US', 'day')).toBe('Sep 3 – Oct 10');
        // Plain spaces whatever the engine's ICU, so server and browser render the same text.
        expect(formatDateRange('2026-09-03', '2026-09-10', 'en-US')).toBe('Sep 3 – 10, 2026');
        expect(formatDateRange('2026-10-05', '2026-10-12', 'en-GB')).toBe('5 – 12 Oct 2026');
        expect(weekdayNames('en-US')[0]).toBe('Sun');
    });

    it('knows where weeks start', () => {
        expect(weekStart('en-US')).toBe(0);
        expect(weekStart('en-GB')).toBe(1);
        expect(weekStart('de-DE')).toBe(1);
        expect(weekStart('not a locale!')).toBe(1);
    });

    it('knows where weeks start without Intl week info, as CLDR does', () => {
        const names = new Intl.DisplayNames('en', { type: 'region' });
        const letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('');
        // ZZ is "Unknown Region".
        const regions = letters
            .flatMap((a) => letters.map((b) => a + b))
            .filter((r) => r !== 'ZZ' && names.of(r) !== r);
        const proto = Intl.Locale.prototype as unknown as Record<string, unknown>;
        const cldr = new Map(regions.map((r) => [r, weekStart(`und-${r}`)]));
        const getWeekInfo = proto.getWeekInfo;
        delete proto.getWeekInfo;
        try {
            expect(weekStart('und-AE')).toBe(1);
            expect(weekStart('und-CN')).toBe(1);
            expect(weekStart('und-IS')).toBe(0);
            expect(weekStart('und-MV')).toBe(5);
            expect(regions.filter((r) => weekStart(`und-${r}`) !== cldr.get(r))).toEqual([]);
        } finally {
            proto.getWeekInfo = getWeekInfo;
        }
    });

    it('places a weekday in a week, and orders a week, from its first day', () => {
        expect(weekdayPlace(1, 1)).toBe(0);
        expect(weekdayPlace(0, 1)).toBe(6);
        expect(weekdayPlace(6, 6)).toBe(0);
        expect(weekdayPlace(5, 6)).toBe(6);
        expect(weekdayOrder(0)).toEqual([0, 1, 2, 3, 4, 5, 6]);
        expect(weekdayOrder(1)).toEqual([1, 2, 3, 4, 5, 6, 0]);
        expect(weekdayOrder(6)).toEqual([6, 0, 1, 2, 3, 4, 5]);
    });

    it('gives the common ranges up to today', () => {
        const r = commonRanges('2026-03-04', 1); // a Wednesday
        expect(r.today).toEqual({ start: '2026-03-04', end: '2026-03-04' });
        expect(r.thisWeek).toEqual({ start: '2026-03-02', end: '2026-03-04' });
        expect(r.last7Days).toEqual({ start: '2026-02-26', end: '2026-03-04' });
        expect(r.last30Days.start).toBe('2026-02-03');
        expect(r.thisMonth).toEqual({ start: '2026-03-01', end: '2026-03-04' });
        expect(r.lastMonth).toEqual({ start: '2026-02-01', end: '2026-02-28' });
        expect(r.thisYear).toEqual({ start: '2026-01-01', end: '2026-03-04' });
        expect(commonRanges('2026-03-04', 0).thisWeek.start).toBe('2026-03-01');
        expect(commonRanges('2026-01-15', 0).lastMonth).toEqual({ start: '2025-12-01', end: '2025-12-31' });
    });
});
