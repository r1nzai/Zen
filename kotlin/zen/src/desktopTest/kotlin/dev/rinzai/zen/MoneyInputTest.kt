package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.moneyinput.CurrencyConversion
import dev.rinzai.zen.moneyinput.MoneyInputState
import dev.rinzai.zen.moneyinput.RatesStatus
import dev.rinzai.zen.moneyinput.rememberMoneyInput
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

@OptIn(ExperimentalTestApi::class)
class MoneyInputTest {
    @Test
    fun takesTheCurrencyCodeInAnyCase() = runComposeUiTest {
        mainClock.autoAdvance = false
        lateinit var money: MoneyInputState
        setContent {
            ZenTheme {
                money = rememberMoneyInput(null, {}, "inr", locale = "en-IN", convert = CurrencyConversion(listOf("INR", "USD"), { null }))
            }
        }
        mainClock.advanceTimeBy(100)
        assertEquals("₹", money.symbol)
        assertEquals(listOf("USD"), money.conversion?.choices)
    }

    @Test
    fun saysWhichPropIsWrongWhenTheCurrencyIsNotACode() {
        val error = assertFailsWith<IllegalArgumentException> {
            runComposeUiTest {
                mainClock.autoAdvance = false
                setContent { ZenTheme { rememberMoneyInput(null, {}, "US") } }
                mainClock.advanceTimeBy(100)
            }
        }
        assertEquals("MoneyInput: currency \"US\" isn’t an ISO 4217 code, such as \"USD\"", error.message)
    }

    @Test
    fun takesRatesThatAreNotRatesAsNone() = runComposeUiTest {
        mainClock.autoAdvance = false
        val good = RateTable("EUR", "2026-09-29", mapOf("INR" to 100.0, "USD" to 1.25))
        val tables = listOf(
            good.copy(rates = mapOf("INR" to 100.0, "USD" to 0.0)),
            good.copy(rates = mapOf("INR" to 100.0, "USD" to Double.NaN)),
            good.copy(rates = mapOf("INR" to 100.0, "usd" to 1.25)),
            good.copy(date = "2026-02-31"),
            good.copy(base = "Euro"),
        )
        var table by mutableStateOf(tables[0])
        var money by mutableStateOf<MoneyInputState?>(null)
        setContent {
            ZenTheme {
                androidx.compose.runtime.key(table) {
                    money = rememberMoneyInput(null, {}, "INR", locale = "en-IN", convert = CurrencyConversion(listOf("USD"), { table }))
                }
            }
        }
        for (t in tables) {
            table = t
            mainClock.advanceTimeBy(100)
            money!!.conversion!!.pick("USD")
            mainClock.advanceTimeBy(100)
            assertEquals(RatesStatus.Error, money!!.conversion!!.status, "$t")
        }
    }

    @Test
    fun readsTheRatesDayWrittenWithoutItsZeros() = runComposeUiTest {
        mainClock.autoAdvance = false
        lateinit var money: MoneyInputState
        setContent {
            ZenTheme {
                money = rememberMoneyInput(null, {}, "INR", locale = "en-IN", convert = CurrencyConversion(listOf("USD"), { RateTable("EUR", "2026-9-3", mapOf("INR" to 100.0, "USD" to 1.25)) }))
            }
        }
        mainClock.advanceTimeBy(100)
        money.conversion!!.pick("USD")
        mainClock.advanceTimeBy(100)
        assertEquals(RatesStatus.Ready, money.conversion!!.status)
        assertEquals("2026-09-03", money.conversion!!.date)
    }
}
