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
}
