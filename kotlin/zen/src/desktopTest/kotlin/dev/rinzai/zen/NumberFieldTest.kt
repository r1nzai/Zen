package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.numberfield.NumberField
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class NumberFieldTest {
    @Test
    fun readsATypedPercentageAsTheVeryFractionItMeans() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<Double?>(null)
        var committed: Double? = null
        setContent {
            ZenTheme {
                NumberField(
                    value,
                    { n, _ -> value = n },
                    onValueCommit = { n, _ -> committed = n },
                    format = NumberOptions(NumberStyle.Percent, maximumFractionDigits = 1),
                    locale = "en",
                    label = "Rate",
                )
            }
        }
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        for ((typed, meant) in listOf("33.3%" to 0.333, "14.3%" to 0.143, "0.7%" to 0.007)) {
            field.performTextReplacement(typed)
            field.performKeyInput { pressKey(Key.Enter) }
            waitForIdle()
            assertEquals(meant, committed, typed)
            assertEquals(meant, value, typed)
        }
    }

    @Test
    fun stepsFromBetweenTwoStepsToTheNextOne() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<Double?>(null)
        setContent { ZenTheme { NumberField(value, { n, _ -> value = n }, label = "n") } }
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        fun after(from: Double, key: Key): Double? {
            runOnIdle { value = from }
            mainClock.advanceTimeByFrame()
            field.performKeyInput { pressKey(key) }
            return runOnIdle { value }
        }
        assertEquals(3.0, after(2.5, Key.DirectionUp))
        assertEquals(3.0, after(2.7, Key.DirectionUp))
        assertEquals(2.0, after(2.3, Key.DirectionDown))
        assertEquals(-3.0, after(-2.5, Key.DirectionDown))
        assertEquals(-2.0, after(-2.5, Key.DirectionUp))
        // Page Up lands on the furthest step within its ten.
        assertEquals(12.0, after(2.5, Key.PageUp))
    }

    @Test
    fun tenStepsAreExactThoughTheirProductDrifts() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<Double?>(0.0)
        setContent { ZenTheme { NumberField(value, { n, _ -> value = n }, step = 0.57, label = "n") } }
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        // 0.57 * 10 is 5.699999999999999.
        field.performKeyInput { pressKey(Key.PageUp) }
        assertEquals(5.7, runOnIdle { value })
    }

    @Test
    fun textThatIsNotANumberGivesNone() = runComposeUiTest {
        mainClock.autoAdvance = false
        var locale by mutableStateOf("en-US")
        var value by mutableStateOf<Double?>(7.0)
        val changes = mutableListOf<Double?>()
        var committed: Double? = null
        setContent {
            ZenTheme {
                NumberField(value, { n, _ -> changes += n; value = n }, onValueCommit = { n, _ -> committed = n }, locale = locale, label = "n")
            }
        }
        val field = onNode(hasSetTextAction())
        for ((tag, typed) in listOf("de-DE" to "1,234.5", "en-US" to "5-3", "en-US" to "1e3", "en-US" to "1a2", "en-US" to "12.3.4")) {
            runOnIdle { locale = tag; value = 7.0; changes.clear(); committed = null }
            mainClock.advanceTimeByFrame()
            field.requestFocus()
            field.performTextReplacement(typed)
            field.performKeyInput { pressKey(Key.Enter) }
            waitForIdle()
            assertEquals(emptyList(), changes, "$tag $typed")
            assertEquals(7.0, committed, "$tag $typed")
        }
    }

    @Test
    fun readsTextAsTheFieldWritesIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        var locale by mutableStateOf("en-US")
        var format by mutableStateOf(NumberOptions())
        var value by mutableStateOf<Double?>(null)
        setContent { ZenTheme { NumberField(value, { n, _ -> value = n }, format = format, locale = locale, label = "n") } }
        val field = onNode(hasSetTextAction())
        val cases = listOf(
            Triple("en-US", NumberOptions(NumberStyle.Currency, currency = "USD"), "-$1,234.50") to -1234.5,
            Triple("en-US", NumberOptions(NumberStyle.Unit, unit = "kilometer"), "12 km") to 12.0,
            Triple("fr-FR", NumberOptions(), "1 234,5") to 1234.5,
            Triple("en-IN", NumberOptions(), "1,52,000") to 152000.0,
            Triple("ar-EG", NumberOptions(), "١٬٢٣٤٫٥") to 1234.5,
        )
        for ((case, expected) in cases) {
            val (tag, options, typed) = case
            runOnIdle { locale = tag; format = options; value = null }
            mainClock.advanceTimeByFrame()
            field.requestFocus()
            field.performTextReplacement(typed)
            waitForIdle()
            assertEquals(expected, value, "$tag $typed")
        }
    }

    @Test
    fun aStepOfZeroOrLessStepsByOne() = runComposeUiTest {
        mainClock.autoAdvance = false
        var step by mutableStateOf(0.0)
        var value by mutableStateOf<Double?>(5.0)
        setContent { ZenTheme { NumberField(value, { n, _ -> value = n }, step = step, label = "n") } }
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        for (s in listOf(0.0, -2.0)) {
            runOnIdle { step = s; value = 5.0 }
            mainClock.advanceTimeByFrame()
            field.performKeyInput { pressKey(Key.DirectionUp) }
            assertEquals(6.0, runOnIdle { value }, "step $s")
            field.performKeyInput { pressKey(Key.PageDown) }
            assertEquals(-4.0, runOnIdle { value }, "step $s")
        }
    }

    @Test
    fun withMaxBelowMinMaxIsMin() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<Double?>(12.0)
        setContent { ZenTheme { NumberField(value, { n, _ -> value = n }, min = 10.0, max = 5.0, label = "n") } }
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        field.performKeyInput { pressKey(Key.MoveEnd) }
        assertEquals(10.0, runOnIdle { value })
        field.performTextReplacement("3")
        mainClock.advanceTimeByFrame()
        field.performKeyInput { pressKey(Key.Enter) }
        assertEquals(10.0, runOnIdle { value })
    }
}
