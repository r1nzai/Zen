import { numberSymbols, toAsciiDigits } from './numerals';

describe('toAsciiDigits', () => {
    it.each([
        ['٠١٢٣٤٥٦٧٨٩', 'Arabic-Indic'],
        ['۰۱۲۳۴۵۶۷۸۹', 'Persian'],
        ['०१२३४५६७८९', 'Devanagari'],
        ['০১২৩৪৫৬৭৮৯', 'Bengali'],
        ['０１２３４５６７８９', 'full-width'],
        ['𝟎𝟏𝟐𝟑𝟒𝟓𝟔𝟕𝟖𝟗', 'mathematical bold, outside the BMP'],
        ['0123456789', 'ASCII'],
    ])('reads %s (%s) as 0 to 9', (digits) => {
        expect(toAsciiDigits(digits)).toBe('0123456789');
    });

    it('leaves everything else as it is', () => {
        expect(toAsciiDigits('١٬٢٣٤٫٥ ₹ a-b')).toBe('1٬234٫5 ₹ a-b');
    });
});

describe('numberSymbols', () => {
    it('gives the locale’s decimal and grouping separators', () => {
        expect(numberSymbols('en-US')).toEqual({ decimal: '.', group: ',' });
        expect(numberSymbols('de-DE')).toEqual({ decimal: ',', group: '.' });
        expect(numberSymbols('fr-FR')).toEqual({ decimal: ',', group: '\u202f' });
    });
});
