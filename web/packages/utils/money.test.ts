// Ported from Sora's money model tests.
import {
    currencySymbol,
    formatAmount,
    formatMoney,
    minorDigits,
    MoneyParseError,
    parseMoney,
    parseMoneyInput,
} from './money';

/** Whole units to minor units (2 decimals). */
const major = (n: number) => n * 100;

describe('money', () => {
    it('knows each currency’s decimals', () => {
        expect(minorDigits('INR')).toBe(2);
        expect(minorDigits('JPY')).toBe(0);
    });

    it('formats with Indian and Western grouping', () => {
        expect(formatMoney(15200000, 'INR', 'en-IN')).toBe('₹1,52,000.00');
        expect(formatMoney(-3274000, 'INR', 'en-IN', { showDecimals: false })).toBe('-₹32,740');
        expect(formatMoney(15200000, 'USD', 'en-US')).toBe('$152,000.00');
        expect(formatMoney(1234567890, 'INR', 'en-IN', { showDecimals: false })).toBe('₹1,23,45,679');
    });

    it('parses input exactly, without float error', () => {
        expect(parseMoney('1,52,000', 'INR', 'en-IN')).toBe(15200000);
        expect(parseMoney('₹ 32,740.50', 'INR', 'en-IN')).toBe(3274050);
        expect(parseMoney('-7000', 'INR', 'en-IN')).toBe(-700000);
        expect(parseMoney('0.1', 'INR', 'en-IN')).toBe(10);
        expect(parseMoney('0.29', 'USD', 'en-US')).toBe(29); // 0.29 * 100 in floats is 28.999…
        expect(parseMoney('.5', 'INR', 'en-IN')).toBe(50);
        expect(parseMoney('1 000 000', 'EUR', 'en-US')).toBe(100000000);
        expect(parseMoney('500', 'JPY', 'en-US')).toBe(500);
    });

    it('rejects malformed input', () => {
        for (const bad of ['', 'abc', '1.234', '1.2.3', '--5', '.', '1e5', '500.5']) {
            const currency = bad === '500.5' ? 'JPY' : 'INR';
            expect(() => parseMoney(bad, currency, 'en-IN')).toThrow(MoneyParseError);
        }
    });
});

describe('parseMoneyInput shorthand', () => {
    it('scales lakh, crore, thousand and million exactly', () => {
        expect(parseMoneyInput('1.5L', 'INR', 'en-IN')).toBe(major(150_000));
        expect(parseMoneyInput('1.52 lakh', 'INR', 'en-IN')).toBe(major(152_000));
        expect(parseMoneyInput('2cr', 'INR', 'en-IN')).toBe(major(20_000_000));
        expect(parseMoneyInput('10k', 'INR', 'en-IN')).toBe(major(10_000));
        expect(parseMoneyInput('1.2m', 'USD', 'en-US')).toBe(major(1_200_000));
        expect(parseMoneyInput('-32.74k', 'INR', 'en-IN')).toBe(-major(32_740));
        expect(parseMoneyInput('0.123456L', 'INR', 'en-IN')).toBe(1234560); // ₹12,345.60
    });

    it('falls back to plain parsing and rejects junk', () => {
        expect(parseMoneyInput('1,52,000', 'INR', 'en-IN')).toBe(major(152_000));
        expect(() => parseMoneyInput('5 bananas', 'INR', 'en-IN')).toThrow(MoneyParseError);
        expect(() => parseMoneyInput('L', 'INR', 'en-IN')).toThrow(MoneyParseError);
        expect(parseMoneyInput('1.2345678L', 'INR', 'en-IN')).toBe(12345678); // ₹1,23,456.78, exact
        expect(() => parseMoneyInput('1.23456789L', 'INR', 'en-IN')).toThrow(MoneyParseError); // finer than a paisa
    });
});

describe('parseMoneyInput sums', () => {
    it('adds and takes away exactly, shorthand and symbols too', () => {
        expect(parseMoneyInput('120 + 45.50', 'USD', 'en-US')).toBe(16550);
        expect(parseMoneyInput('0.10+0.20', 'USD', 'en-US')).toBe(30);
        expect(parseMoneyInput('1,200 - 300 + 12.25', 'USD', 'en-US')).toBe(91225);
        expect(parseMoneyInput('10k+1.5k', 'INR', 'en-IN')).toBe(major(11_500));
        expect(parseMoneyInput('$100 − $25', 'USD', 'en-US')).toBe(7500);
        expect(parseMoneyInput('-20 + 5', 'USD', 'en-US')).toBe(-1500);
    });

    it('multiplies and divides by plain numbers before adding, rounding to the cent', () => {
        expect(parseMoneyInput('3 * 12.99', 'USD', 'en-US')).toBe(3897);
        expect(parseMoneyInput('12.99 × 3 + 5', 'USD', 'en-US')).toBe(4397);
        expect(parseMoneyInput('100 / 3', 'USD', 'en-US')).toBe(3333);
        expect(parseMoneyInput('200 ÷ 3', 'USD', 'en-US')).toBe(6667);
        expect(parseMoneyInput('10.01 * 0.5', 'USD', 'en-US')).toBe(501); // 5.005 rounds half away from zero
        expect(parseMoneyInput('1500 / 4', 'JPY', 'en-US')).toBe(375);
    });

    it('rejects a sum that is not one', () => {
        expect(() => parseMoneyInput('100 +', 'USD', 'en-US')).toThrow(MoneyParseError);
        expect(() => parseMoneyInput('100 / 0', 'USD', 'en-US')).toThrow(MoneyParseError);
        expect(() => parseMoneyInput('100 * $2', 'USD', 'en-US')).toThrow(MoneyParseError);
        expect(() => parseMoneyInput('5 bananas + 2', 'USD', 'en-US')).toThrow(MoneyParseError);
    });
});

describe('formatAmount', () => {
    it('omits the symbol and shows decimals only when needed', () => {
        expect(formatAmount(major(152_000), 'INR', 'en-IN')).toBe('1,52,000');
        expect(formatAmount(3274050, 'INR', 'en-IN')).toBe('32,740.50');
        expect(formatAmount(-major(1_000_000), 'USD', 'en-US')).toBe('-1,000,000');
        expect(currencySymbol('INR', 'en-IN')).toBe('₹');
        expect(currencySymbol('EUR', 'de-DE')).toBe('€');
    });
});

describe('money in every locale', () => {
    // Comma decimals, dot and apostrophe grouping, the U+2212 minus, Arabic, Persian and Devanagari digits, bidi marks.
    const locales = ['fr', 'de', 'de-CH', 'fi', 'ar', 'ar-EG', 'fa', 'hi', 'mr'];
    const currencies = ['JPY', 'EUR', 'KWD']; // 0, 2 and 3 decimals
    const amounts = [0, 1, -1, 2000, -2000, 123456, -1234567, 9007199254740991, -9007199254740991];

    it('reads back every amount it shows', () => {
        const wrong: string[] = [];
        for (const locale of locales)
            for (const currency of currencies)
                for (const amount of amounts) {
                    const shown = formatAmount(amount, currency, locale);
                    for (const parse of [parseMoney, parseMoneyInput]) {
                        let read: number | string;
                        try {
                            read = parse(shown, currency, locale);
                        } catch {
                            read = 'not an amount';
                        }
                        if (read !== amount)
                            wrong.push(
                                `${parse.name} ${locale} ${currency}: ${amount} shown as ${JSON.stringify(shown)} reads ${read}`,
                            );
                    }
                }
        expect(wrong).toEqual([]);
    });

    it('formats amounts past a double’s precision exactly', () => {
        expect(formatAmount(9007199254740991, 'USD', 'en-US')).toBe('90,071,992,547,409.91');
        expect(formatAmount(-9007199254740991, 'KWD', 'en-US')).toBe('-9,007,199,254,740.991');
        expect(formatMoney(9007199254740991, 'USD', 'en-US')).toBe('$90,071,992,547,409.91');
    });

    it('reads what people type in a comma-decimal locale', () => {
        expect(parseMoneyInput('1.234,56', 'EUR', 'de')).toBe(123456);
        expect(parseMoneyInput('1,5k', 'EUR', 'de')).toBe(150000);
        expect(parseMoneyInput('12,50 + 3', 'EUR', 'de')).toBe(1550);
        expect(parseMoneyInput('1.234', 'KWD', 'de')).toBe(1234000);
    });
});
