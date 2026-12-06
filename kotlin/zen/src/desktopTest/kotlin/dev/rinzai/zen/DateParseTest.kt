package dev.rinzai.zen

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.calendar.Calendar
import dev.rinzai.zen.timefield.TimeField
import dev.rinzai.zen.timefield.formatTime
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNull

/* Dates, months and times are read where they come in: a 0 left out is put back, and one that isn't real is none. */
@OptIn(ExperimentalTestApi::class)
class DateParseTest {
    @Test
    fun placesAWeekdayInAWeekAndOrdersAWeekFromItsFirstDay() {
        assertEquals(0, weekdayPlace(1, 1))
        assertEquals(6, weekdayPlace(0, 1))
        assertEquals(0, weekdayPlace(6, 6))
        assertEquals(6, weekdayPlace(5, 6))
        assertEquals(listOf(0, 1, 2, 3, 4, 5, 6), weekdayOrder(0))
        assertEquals(listOf(1, 2, 3, 4, 5, 6, 0), weekdayOrder(1))
        assertEquals(listOf(6, 0, 1, 2, 3, 4, 5), weekdayOrder(6))
        assertEquals("2026-03-01", commonRanges("2026-03-04", 0).thisWeek.start)
    }

    @Test
    fun readsADatePaddingAMonthOrDayWrittenWithoutItsZero() {
        assertEquals("2026-09-03", parseDate("2026-09-03"))
        assertEquals("2026-09-03", parseDate("2026-9-3"))
        assertEquals("2028-02-29", parseDate("2028-2-29"))
        for (notADate in listOf("2026-02-31", "2026-13-01", "2026-00-10", "2026-09-00", "26-9-3", "2026-09", "2026-09-03T10:00", "", " 2026-09-03", null, 20260903))
            assertNull(parseDate(notADate), "$notADate")
    }

    @Test
    fun formatsAndCountsWithADateWrittenWithoutItsZerosAndRefusesOneThatIsNot() {
        assertEquals("Sep 3, 2026", formatDate("2026-9-3", "en-US"))
        assertEquals("2026-10-01", addDays("2026-9-30", 1))
        assertEquals("Not a date: \"2026-02-31\"", assertFailsWith<IllegalArgumentException> { formatDate("2026-02-31", "en-US") }.message)
        assertFailsWith<IllegalArgumentException> { addDays("2026-02-31", 1) }
        assertFailsWith<IllegalArgumentException> { dayOfWeek("2026-13-01") }
    }

    @Test
    fun readsAMonthPaddingOneWrittenWithoutItsZero() {
        assertEquals("2026-09", parseMonth("2026-09"))
        assertEquals("2026-09", parseMonth("2026-9"))
        for (notAMonth in listOf("2026-13", "2026-0", "26-9", "2026-09-01", "", null, 202609)) assertNull(parseMonth(notAMonth), "$notAMonth")
        assertEquals("Sep 2026", formatMonth("2026-9", "en-US"))
        assertEquals("Not a month: \"2026-13\"", assertFailsWith<IllegalArgumentException> { formatMonth("2026-13", "en-US") }.message)
    }

    @Test
    fun calendarTakesADateWrittenWithoutItsZerosAndOneThatIsNotIsNone() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { Calendar("2026-9-3", {}, locale = "en-US", min = "2026-9-2") } }
        mainClock.advanceTimeBy(500)
        onNodeWithText("September 2026").assertExists()
        onNodeWithContentDescription("Thursday, September 3, 2026").assert(SemanticsMatcher.expectValue(SemanticsProperties.ToggleableState, ToggleableState.On))
        onNodeWithContentDescription("Tuesday, September 1, 2026").assertIsNotEnabled()
    }

    @Test
    fun calendarTakesADateThatIsNotOneAsNone() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { Calendar("2026-02-31", {}, locale = "en-US", defaultMonth = "2026-2") } }
        mainClock.advanceTimeBy(500)
        onNodeWithText("February 2026").assertExists()
        assertEquals(0, onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.ToggleableState, ToggleableState.On)).fetchSemanticsNodes().size)
    }

    @Test
    fun timeFieldTakesATimeWrittenWithoutTheHoursZeroAndOneThatIsNotIsNone() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                TimeField("9:30", {}, locale = "en-GB", label = "Starts")
                TimeField("25:99", {}, locale = "en-GB", label = "Never")
            }
        }
        mainClock.advanceTimeBy(500)
        val hours = onAllNodesWithContentDescription("Hour").fetchSemanticsNodes()
        assertEquals(listOf("09", null), hours.map { it.config.getOrNull(SemanticsProperties.StateDescription) })
        assertEquals("09:30", formatTime("9:30", "en-GB"))
        assertEquals("9:30 AM", formatTime("9:30", "en-US"))
        assertFailsWith<IllegalArgumentException> { formatTime("25:99", "en-US") }
    }
}
