/**
 * `text` as a search compares it: lower case by `locale`'s rules, accents dropped. So "istanbul"
 * finds "İstanbul" and "cafe" finds "Café"; in Turkish, "ışık" finds "Işık".
 */
export function fold(text: string, locale: string): string {
    // Only the accents Latin, Greek and Cyrillic letters take: other scripts' marks (Devanagari's vowel signs) spell the word.
    return text
        .toLocaleLowerCase(locale)
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '');
}
