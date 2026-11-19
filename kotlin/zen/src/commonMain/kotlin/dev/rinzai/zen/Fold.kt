package dev.rinzai.zen

// Only the accents Latin, Greek and Cyrillic letters take: other scripts' marks (Devanagari's vowel signs) spell the word.
private val Accents = Regex("[\u0300-\u036f]")

/**
 * `text` as a search compares it: lower case by `locale`'s rules, accents dropped. So "istanbul"
 * finds "İstanbul" and "cafe" finds "Café"; in Turkish, "ışık" finds "Işık".
 */
internal fun fold(text: String, locale: String): String = decompose(localeLowercase(text, locale)).replace(Accents, "")

/** `text` in lower case by `locale`'s rules (Turkish's dotless ı among them), as toLocaleLowerCase writes it. */
internal expect fun localeLowercase(text: String, locale: String): String

/** `text` decomposed canonically (NFD): an accented letter as the letter, then its accent. */
internal expect fun decompose(text: String): String
