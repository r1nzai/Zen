package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.runComposeUiTest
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
}
