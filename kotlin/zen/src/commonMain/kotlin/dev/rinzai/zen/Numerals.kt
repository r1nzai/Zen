package dev.rinzai.zen

/** Every decimal digit, from any script (Arabic-Indic ٣, Devanagari ३, full-width ３), as its ASCII digit; everything else as it is. */
internal fun toAsciiDigits(text: String): String = buildString(text.length) {
    for (c in text) append(c.digitToIntOrNull()?.let { '0' + it } ?: c)
}

/** Marks that keep right-to-left text in order; never part of what a number says. */
internal val BidiMarks = setOf("\u200E", "\u200F", "\u061C")

/** The locale's decimal separator and grouping separator: "." and "," in English, "," and "." in German. */
internal data class NumberSymbols(val decimal: String, val group: String)

internal fun numberSymbols(locale: String): NumberSymbols {
    val symbols = { n: Double -> codePoints(toAsciiDigits(formatNumber(n, locale))).filter { it.length != 1 || it[0] !in '0'..'9' }.distinct().joinToString("") }
    return NumberSymbols(decimal = symbols(1.5), group = symbols(1234567.0))
}
