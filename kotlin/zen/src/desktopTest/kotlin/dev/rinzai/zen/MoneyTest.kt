package dev.rinzai.zen

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

/** The web library's money tests, so both parse and format alike. */
class MoneyTest {
    private fun major(n: Long) = n * 100

    @Test
    fun digits() {
        assertEquals(2, currencyDigits("INR"))
        assertEquals(0, currencyDigits("JPY"))
    }

    @Test
    fun formats() {
        assertEquals("₹1,52,000.00", formatMoney(15200000, "INR", "en-IN"))
        assertEquals("-₹32,740", formatMoney(-3274000, "INR", "en-IN", showDecimals = false))
        assertEquals("$152,000.00", formatMoney(15200000, "USD", "en-US"))
        assertEquals("₹1,23,45,679", formatMoney(1234567890, "INR", "en-IN", showDecimals = false))
    }

    @Test
    fun parses() {
        assertEquals(15200000, parseMoney("1,52,000", "INR", "en-IN"))
        assertEquals(3274050, parseMoney("₹ 32,740.50", "INR", "en-IN"))
        assertEquals(-700000, parseMoney("-7000", "INR", "en-IN"))
        assertEquals(10, parseMoney("0.1", "INR", "en-IN"))
        assertEquals(29, parseMoney("0.29", "USD", "en-US"))
        assertEquals(50, parseMoney(".5", "INR", "en-IN"))
        assertEquals(100000000, parseMoney("1 000 000", "EUR", "en-US"))
        assertEquals(500, parseMoney("500", "JPY", "en-US"))
        for (bad in listOf("", "abc", "1.234", "1.2.3", "--5", ".", "1e5", "500.5")) {
            assertFailsWith<MoneyParseError>(bad) { parseMoney(bad, if (bad == "500.5") "JPY" else "INR", "en-IN") }
        }
    }

    @Test
    fun shorthand() {
        assertEquals(major(150_000), parseMoneyInput("1.5L", "INR", "en-IN"))
        assertEquals(major(152_000), parseMoneyInput("1.52 lakh", "INR", "en-IN"))
        assertEquals(major(20_000_000), parseMoneyInput("2cr", "INR", "en-IN"))
        assertEquals(major(10_000), parseMoneyInput("10k", "INR", "en-IN"))
        assertEquals(major(1_200_000), parseMoneyInput("1.2m", "USD", "en-US"))
        assertEquals(-major(32_740), parseMoneyInput("-32.74k", "INR", "en-IN"))
        assertEquals(1234560, parseMoneyInput("0.123456L", "INR", "en-IN"))
        assertEquals(major(152_000), parseMoneyInput("1,52,000", "INR", "en-IN"))
        assertFailsWith<MoneyParseError> { parseMoneyInput("5 bananas", "INR", "en-IN") }
        assertFailsWith<MoneyParseError> { parseMoneyInput("L", "INR", "en-IN") }
        assertEquals(12345678, parseMoneyInput("1.2345678L", "INR", "en-IN"))
        assertFailsWith<MoneyParseError> { parseMoneyInput("1.23456789L", "INR", "en-IN") }
    }

    @Test
    fun sums() {
        assertEquals(16550, parseMoneyInput("120 + 45.50", "USD", "en-US"))
        assertEquals(30, parseMoneyInput("0.10+0.20", "USD", "en-US"))
        assertEquals(91225, parseMoneyInput("1,200 - 300 + 12.25", "USD", "en-US"))
        assertEquals(major(11_500), parseMoneyInput("10k+1.5k", "INR", "en-IN"))
        assertEquals(7500, parseMoneyInput("$100 − $25", "USD", "en-US"))
        assertEquals(-1500, parseMoneyInput("-20 + 5", "USD", "en-US"))
        assertEquals(3897, parseMoneyInput("3 * 12.99", "USD", "en-US"))
        assertEquals(4397, parseMoneyInput("12.99 × 3 + 5", "USD", "en-US"))
        assertEquals(3333, parseMoneyInput("100 / 3", "USD", "en-US"))
        assertEquals(6667, parseMoneyInput("200 ÷ 3", "USD", "en-US"))
        assertEquals(501, parseMoneyInput("10.01 * 0.5", "USD", "en-US"))
        assertEquals(375, parseMoneyInput("1500 / 4", "JPY", "en-US"))
        for (bad in listOf("100 +", "100 / 0", "100 * $2", "5 bananas + 2")) {
            assertFailsWith<MoneyParseError>(bad) { parseMoneyInput(bad, "USD", "en-US") }
        }
    }

    @Test
    fun amounts() {
        assertEquals("1,52,000", formatAmount(major(152_000), "INR", "en-IN"))
        assertEquals("32,740.50", formatAmount(3274050, "INR", "en-IN"))
        assertEquals("-1,000,000", formatAmount(-major(1_000_000), "USD", "en-US"))
        assertEquals("₹", currencySymbol("INR", "en-IN"))
        assertEquals("€", currencySymbol("EUR", "de-DE"))
    }

    @Test
    fun readsBackEveryAmountItShowsInEveryLocale() {
        // Comma decimals, dot and apostrophe grouping, the U+2212 minus, Arabic, Persian and Devanagari digits, bidi marks.
        val locales = listOf("fr", "de", "de-CH", "fi", "ar", "ar-EG", "fa", "hi", "mr")
        val currencies = listOf("JPY", "EUR", "KWD") // 0, 2 and 3 decimals
        val amounts = listOf(0L, 1, -1, 2000, -2000, 123456, -1234567, 9007199254740991, -9007199254740991)
        val parsers = mapOf<String, (String, String, String) -> Money>("parseMoney" to ::parseMoney, "parseMoneyInput" to ::parseMoneyInput)
        val wrong = mutableListOf<String>()
        for (locale in locales) for (currency in currencies) for (amount in amounts) {
            val shown = formatAmount(amount, currency, locale)
            for ((name, parse) in parsers) {
                val read = try {
                    parse(shown, currency, locale).toString()
                } catch (_: MoneyParseError) {
                    "not an amount"
                }
                if (read != amount.toString()) wrong += "$name $locale $currency: $amount shown as \"$shown\" reads $read"
            }
        }
        assertEquals(emptyList(), wrong)
    }

    @Test
    fun formatsAmountsPastADoublesPrecisionExactly() {
        assertEquals("90,071,992,547,409.91", formatAmount(9007199254740991, "USD", "en-US"))
        assertEquals("-9,007,199,254,740.991", formatAmount(-9007199254740991, "KWD", "en-US"))
        assertEquals("$90,071,992,547,409.91", formatMoney(9007199254740991, "USD", "en-US"))
    }

    @Test
    fun readsWhatPeopleTypeInACommaDecimalLocale() {
        assertEquals(123456, parseMoneyInput("1.234,56", "EUR", "de"))
        assertEquals(150000, parseMoneyInput("1,5k", "EUR", "de"))
        assertEquals(1550, parseMoneyInput("12,50 + 3", "EUR", "de"))
        assertEquals(1234000, parseMoneyInput("1.234", "KWD", "de"))
    }
}
