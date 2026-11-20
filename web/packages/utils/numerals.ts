import { numberFormat } from './intl';

const DIGIT = /\p{Nd}/u;
const DIGITS = /\p{Nd}/gu;

/**
 * Every decimal digit, from any script (Arabic-Indic ٣, Devanagari ३, full-width ３), as its
 * ASCII digit; everything else as it is. Unicode encodes each script's digits as a run of ten, 0
 * to 9, so a digit's value is how far it is into its run.
 */
export function toAsciiDigits(text: string): string {
    return text.replace(DIGITS, (d) => {
        const cp = d.codePointAt(0)!;
        let n = 0;
        while (DIGIT.test(String.fromCodePoint(cp - n - 1))) n++;
        return String(n % 10);
    });
}

/** The marks that keep right-to-left text in order; never part of what a number says. */
export const BIDI_MARKS = /[\u200e\u200f\u061c]/g;

/** The locale's decimal separator and grouping separator: "." and "," in English, "," and "." in German. */
export function numberSymbols(locale: string): { decimal: string; group: string } {
    const parts = numberFormat(locale).formatToParts(1234567.5);
    return {
        decimal: parts.find((p) => p.type === 'decimal')?.value ?? '.',
        group: parts.find((p) => p.type === 'group')?.value ?? ',',
    };
}
