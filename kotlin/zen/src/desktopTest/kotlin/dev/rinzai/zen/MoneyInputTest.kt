package dev.rinzai.zen

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.moneyinput.CurrencyConversion
import dev.rinzai.zen.moneyinput.MoneyInputState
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
}
