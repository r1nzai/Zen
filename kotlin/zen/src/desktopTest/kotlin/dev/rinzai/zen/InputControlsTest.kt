package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.test.withKeyDown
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
}
