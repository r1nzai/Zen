package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.test.withKeyDown
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.codeinput.CodeInput
import dev.rinzai.zen.rangeslider.RangeSlider
import dev.rinzai.zen.repeatpicker.RepeatPicker
import dev.rinzai.zen.taginput.TagInput
import dev.rinzai.zen.timefield.TimeField
import kotlin.test.Test
import kotlin.test.assertEquals

/* Input controls keep what the user typed or pasted, report only real changes, and leave shortcuts alone. */
@OptIn(ExperimentalTestApi::class)
class InputControlsTest {
    @Test
    fun timeFieldShowsATimeSetFromOutsideAfterAPartWasCleared() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<String?>("09:30")
        setContent { ZenTheme { TimeField(value, { value = it }, locale = "en-GB", label = "At") } }
        mainClock.advanceTimeBy(500)
        val hour = onNodeWithContentDescription("Hour")
        hour.requestFocus()
        hour.performKeyInput { pressKey(Key.Backspace) }
        mainClock.advanceTimeBy(300)
        assertEquals(null, value)
        value = "18:45"
        mainClock.advanceTimeBy(300)
        hour.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "18"))
        onNodeWithContentDescription("Minute").assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "45"))
    }

    @Test
    fun timeFieldLeavesKeysHeldWithCtrlMetaOrAltAlone() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<String?>("09:30")
        setContent { ZenTheme { TimeField(value, { value = it }, locale = "en-US", label = "At") } }
        mainClock.advanceTimeBy(500)
        val minute = onNodeWithContentDescription("Minute")
        minute.requestFocus()
        minute.performKeyInput { withKeyDown(Key.CtrlLeft) { pressKey(Key.DirectionUp) } }
        minute.performKeyInput { withKeyDown(Key.AltLeft) { pressKey(Key.Backspace) } }
        val period = onNodeWithContentDescription("AM/PM")
        period.requestFocus()
        period.performKeyInput { withKeyDown(Key.CtrlLeft) { pressKey(Key.P) } }
        mainClock.advanceTimeBy(300)
        assertEquals("09:30", value)
        minute.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "30"))
    }

    @Test
    fun tagInputKeepsWhatValidateRefusesToBePutRight() = runComposeUiTest {
        mainClock.autoAdvance = false
        var tags by mutableStateOf(listOf("food"))
        val email = Regex("^\\S+@\\S+\\.\\S+$")
        setContent { ZenTheme { TagInput(tags, { tags = it }, label = "Emails", validate = { email.matches(it) }) } }
        mainClock.advanceTimeBy(300)
        val input = onNodeWithContentDescription("Emails")
        input.requestFocus()
        input.performTextInput("ann@example")
        input.performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(300)
        assertEquals(listOf("food"), tags)
        input.assertTextEquals("ann@example")
        input.performTextInput(",")
        mainClock.advanceTimeBy(300)
        assertEquals(listOf("food"), tags)
        input.assertTextEquals("ann@example")
        // A pasted list: what may go in does, and what's refused stays in the field.
        input.performTextReplacement("")
        input.performTextInput("a@x.co, nope\nb@x.co, never")
        mainClock.advanceTimeBy(300)
        assertEquals(listOf("food", "a@x.co", "b@x.co"), tags)
        input.assertTextEquals("nope, never")
        input.performTextReplacement("nope@x.co, never@x.co")
        input.performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(300)
        assertEquals(listOf("food", "a@x.co", "b@x.co", "nope@x.co", "never@x.co"), tags)
        input.assertTextEquals("")
    }

    /** Drags from the thumb at `from` to `to`, on Amount's 0–1000 track. */
    private fun ComposeUiTest.drag(from: Float, vararg to: Float) {
        onNodeWithContentDescription("Amount").performMouseInput {
            val r = 10.dp.toPx()
            fun at(v: Float) = Offset(r + (width - 2 * r) * v / 1000f, height / 2f)
            moveTo(at(from))
            press()
            for (v in to) moveTo(at(v))
            release()
        }
        mainClock.advanceTimeBy(300)
    }

    @Test
    fun rangeSliderCommitsOnlyAChange() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf(0f..500f)
        val commits = mutableListOf<ClosedFloatingPointRange<Float>>()
        setContent { ZenTheme { RangeSlider(value, { value = it }, "Amount", min = 0f, max = 1000f, step = 10f, onValueCommit = { commits += it }) } }
        mainClock.advanceTimeBy(500)
        val low = onNodeWithContentDescription("Minimum")
        low.requestFocus()
        low.performKeyInput { pressKey(Key.DirectionLeft); pressKey(Key.MoveHome) }
        drag(500f)
        drag(500f, 600f, 500f)
        mainClock.advanceTimeBy(300)
        assertEquals(0f..500f, value)
        assertEquals(emptyList(), commits)
        low.requestFocus()
        low.performKeyInput { pressKey(Key.DirectionRight) }
        drag(500f, 520f, 550f)
        mainClock.advanceTimeBy(300)
        assertEquals(listOf(10f..500f, 10f..550f), commits)
    }

    @Test
    fun rangeSliderThumbsThatHaveMetAreDraggedApartTheWayTheDragGoes() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf(300f..300f)
        val commits = mutableListOf<ClosedFloatingPointRange<Float>>()
        setContent { ZenTheme { RangeSlider(value, { value = it }, "Amount", min = 0f, max = 1000f, step = 10f, onValueCommit = { commits += it }) } }
        mainClock.advanceTimeBy(500)
        // Met low on the track, left moves the low thumb…
        drag(300f, 250f, 200f)
        assertEquals(200f..300f, value)
        onNodeWithContentDescription("Minimum").assertIsFocused()
        value = 300f..300f
        drag(300f, 400f)
        assertEquals(300f..400f, value)
        onNodeWithContentDescription("Maximum").assertIsFocused()
        // …and met high on it, right moves the high one.
        value = 800f..800f
        mainClock.advanceTimeBy(300)
        drag(800f, 900f)
        assertEquals(800f..900f, value)
        value = 800f..800f
        mainClock.advanceTimeBy(300)
        drag(800f, 700f)
        assertEquals(700f..800f, value)
        assertEquals(listOf(200f..300f, 300f..400f, 800f..900f, 700f..800f), commits)
    }

    @Test
    fun codeInputTakesDigitsFromAnyScriptAsAscii() = runComposeUiTest {
        mainClock.autoAdvance = false
        var code by mutableStateOf("")
        setContent { ZenTheme { CodeInput(code, { code = it }, length = 4, label = "Code") } }
        mainClock.advanceTimeBy(300)
        val field = onNodeWithContentDescription("Code")
        field.requestFocus()
        for (typed in listOf("١٢٣٤", "۱۲۳۴", "१२३४", "１２３４")) {
            code = ""
            mainClock.advanceTimeBy(100)
            field.performTextReplacement(typed)
            mainClock.advanceTimeBy(100)
            assertEquals("1234", code, typed)
        }
    }

    @Test
    fun repeatPickerReadsHowManyInAnyScriptsDigits() = runComposeUiTest {
        mainClock.autoAdvance = false
        var rule by mutableStateOf(Repeat(1, RepeatUnit.Day))
        setContent { ZenTheme { RepeatPicker(rule, { rule = it }, locale = "en-US") } }
        mainClock.advanceTimeBy(300)
        for (typed in listOf("١٢", "۱۲", "१२", "１２")) {
            rule = Repeat(1, RepeatUnit.Day)
            mainClock.advanceTimeBy(100)
            onNodeWithContentDescription("How many").performTextReplacement(typed)
            mainClock.advanceTimeBy(100)
            assertEquals(Repeat(12, RepeatUnit.Day), rule, typed)
        }
    }
}
