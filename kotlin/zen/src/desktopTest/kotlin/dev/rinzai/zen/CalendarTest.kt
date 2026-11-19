package dev.rinzai.zen

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.test.withKeyDown
import dev.rinzai.zen.calendar.Calendar
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class CalendarTest {
    @Test
    fun aDayClickedOutsideTheMonthKeepsTheTabStopAndTheArrowsStepFromIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<DateString?>(null)
        setContent { ZenTheme { Calendar(value, { value = it }, locale = "en-US", defaultMonth = "2026-11") } }
        mainClock.advanceTimeBy(500)
        onNodeWithContentDescription("Thursday, December 3, 2026").performClick()
        mainClock.advanceTimeBy(300)
        assertEquals("2026-12-03", value)
        onNodeWithContentDescription("Thursday, December 3, 2026").assertIsFocused().performKeyInput { pressKey(Key.DirectionRight) }
        mainClock.advanceTimeBy(300)
        onNodeWithText("December 2026").assertExists()
        onNodeWithContentDescription("Friday, December 4, 2026").assertIsFocused()
    }

    @Test
    fun leavesKeysHeldWithAltCtrlOrMetaToTheAppAndShiftPageUpIsAYear() = runComposeUiTest {
        mainClock.autoAdvance = false
        val passedOn = mutableListOf<Key>()
        setContent {
            ZenTheme {
                Box(Modifier.onKeyEvent { if (it.type == KeyEventType.KeyDown) passedOn += it.key; false }) {
                    Calendar("2026-10-06", { }, locale = "en-US")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val chosen = onNodeWithContentDescription("Tuesday, October 6, 2026")
        chosen.requestFocus()
        mainClock.advanceTimeBy(300)
        chosen.performKeyInput {
            withKeyDown(Key.AltLeft) { pressKey(Key.DirectionLeft) }
            withKeyDown(Key.MetaLeft) { pressKey(Key.DirectionRight) }
            withKeyDown(Key.CtrlLeft) { pressKey(Key.PageUp) }
            withKeyDown(Key.CtrlLeft) { pressKey(Key.MoveHome) }
        }
        mainClock.advanceTimeBy(300)
        assertEquals(listOf(Key.DirectionLeft, Key.DirectionRight, Key.PageUp, Key.MoveHome), passedOn.filter { it in listOf(Key.DirectionLeft, Key.DirectionRight, Key.PageUp, Key.MoveHome) })
        chosen.assertIsFocused().performKeyInput { withKeyDown(Key.ShiftLeft) { pressKey(Key.PageUp) } }
        mainClock.advanceTimeBy(300)
        onNodeWithContentDescription("Monday, October 6, 2025").assertIsFocused()
    }
}
