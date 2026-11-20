package dev.rinzai.zen

import kotlin.math.abs
import kotlin.math.roundToLong

/** Exchange rates: units of each currency per 1 unit of `base` (e.g. as the ECB publishes them). */
data class RateTable(
    val base: String,
    /** Day the rates are for. */
    val date: DateString,
    val rates: Map<String, Double>,
)

/** A converted amount's original, kept so it's never lost. */
data class ForeignAmount(
    val currency: String,
    /** Minor units of `currency`. */
    val amount: Money,
    /** Units of the home currency per 1 unit of `currency`. */
    val rate: Double,
    /** Day of the rate used. */
    val date: DateString,
)

class RateUnavailableError(message: String) : IllegalArgumentException(message)

private val CODE = Regex("^[A-Z]{3}$")

/** Whether a table (e.g. decoded from a fetched response) is well-formed: codes, a date, and rates above 0. */
fun isRateTable(table: RateTable): Boolean =
    CODE.matches(table.base) &&
        parseDate(table.date) != null &&
        table.rates.all { (code, rate) -> CODE.matches(code) && rate.isFinite() && rate > 0 }

/** How many `to` per 1 `from`, via the table's base. Throws RateUnavailableError for a currency it lacks. */
fun rateBetween(table: RateTable, from: String, to: String): Double {
    if (from == to) return 1.0
    val per = { c: String -> if (c == table.base) 1.0 else table.rates[c] }
    val f = per(from)?.takeIf { it != 0.0 }
    val t = per(to)?.takeIf { it != 0.0 }
    if (f == null || t == null) throw RateUnavailableError("No rate for ${if (f == null) from else to}")
    return t / f
}

/**
 * Converts minor units between currencies (with different decimal places,
 * e.g. JPY has none). Rounded once, to the nearest minor unit of `to`
 * (halves away from zero, so a refund mirrors its charge).
 */
fun convertMinor(amount: Money, rate: Double, from: String, to: String): Money {
    val shift = currencyDigits(to) - currencyDigits(from)
    var scale = 1.0
    repeat(abs(shift)) { scale *= 10 }
    val exact = amount * rate * (if (shift >= 0) scale else 1 / scale)
    val minor = abs(exact).roundToLong()
    return if (exact < 0) -minor else minor
}
