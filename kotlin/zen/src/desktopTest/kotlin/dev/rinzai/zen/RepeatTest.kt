package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.repeatpicker.RepeatPicker
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class RepeatTest {
    @Test
    fun saysItPlainly() {
        assertEquals("Every day", describeRepeat(Repeat(1, RepeatUnit.Day), "en-US"))
        assertEquals("Every 2 weeks on Mon, Thu", describeRepeat(Repeat(2, RepeatUnit.Week, weekdays = listOf(4, 1)), "en-US"))
        assertEquals("Every month on day 5", describeRepeat(Repeat(1, RepeatUnit.Month, day = 5), "en-US"))
        assertEquals("Every 3 months on the last day", describeRepeat(Repeat(3, RepeatUnit.Month, day = -1), "en-US"))
        assertEquals("Every year on Sep 3", describeRepeat(Repeat(1, RepeatUnit.Year), "en-US", "2026-09-03"))
    }

    @Test
    fun listsWeekdaysInTheOrderOfTheWeekTheRuleCountsInSundaysIfItNamesNone() {
        val rule = Repeat(2, RepeatUnit.Week, weekdays = listOf(0, 1))
        assertEquals("Every 2 weeks on Sun, Mon", describeRepeat(rule, "en-US"))
        assertEquals("Every 2 weeks on Sun, Mon", describeRepeat(rule, "en-GB"))
        assertEquals("Every 2 weeks on Mon, Sun", describeRepeat(rule.copy(weekStartsOn = 1), "en-GB"))
    }

    @Test
    fun listsAsIntlDoes() {
        // Intl.ListFormat(locale, { style: 'short', type: 'unit' }).
        assertEquals("A, B, C", formatUnitList(listOf("A", "B", "C"), "en-US"))
        assertEquals("A, B et C", formatUnitList(listOf("A", "B", "C"), "fr-FR"))
        assertEquals("A y B", formatUnitList(listOf("A", "B"), "es-MX"))
    }

    @Test
    fun stepsDaysAndWeeksFromTheStart() {
        assertEquals(listOf("2026-03-30", "2026-04-02", "2026-04-05"), nextOccurrences(Repeat(3, RepeatUnit.Day), "2026-03-30", 3))
        // 2026-03-04 is a Wednesday: every 2 weeks on Mon and Thu.
        assertEquals(
            listOf("2026-03-05", "2026-03-16", "2026-03-19", "2026-03-30"),
            nextOccurrences(Repeat(2, RepeatUnit.Week, weekdays = listOf(1, 4)), "2026-03-04", 4),
        )
    }

    @Test
    fun countsWeeksFromTheRulesFirstDayOfTheWeekSundayUnlessItNamesOne() {
        // 2026-11-16 is a Monday. Every 2 weeks on Monday and Sunday:
        val rule = Repeat(2, RepeatUnit.Week, weekdays = listOf(1, 0))
        // weeks from Monday, so the Sunday six days on is in the same week;
        assertEquals(listOf("2026-11-16", "2026-11-22", "2026-11-30"), nextOccurrences(rule.copy(weekStartsOn = 1), "2026-11-16", 3))
        // weeks from Sunday, so it's the next week's, which is skipped.
        assertEquals(listOf("2026-11-16", "2026-11-29", "2026-11-30"), nextOccurrences(rule, "2026-11-16", 3))
        assertEquals(listOf("2026-11-16", "2026-11-29", "2026-11-30"), nextOccurrences(rule.copy(weekStartsOn = 0), "2026-11-16", 3))
    }

    @Test
    fun stepsWeeksFromAStartBefore1970() {
        // 1965-03-01 is a Monday.
        assertEquals(listOf("1965-03-01", "1965-03-08"), nextOccurrences(Repeat(1, RepeatUnit.Week, weekdays = listOf(1)), "1965-03-01", 2))
    }

    @Test
    fun pickerCountsWeeksFromTheLocalesFirstDayAndTheRuleItGivesSaysSo() = runComposeUiTest {
        mainClock.autoAdvance = false
        var rule by mutableStateOf(Repeat(2, RepeatUnit.Week, weekdays = listOf(1, 0)))
        // 2026-11-16 is a Monday; en-GB weeks run Monday to Sunday.
        setContent { ZenTheme { RepeatPicker(rule, { rule = it }, locale = "en-GB", start = "2026-11-16") } }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Every 2 weeks on Mon, Sun\nNext: 16 Nov 2026, 22 Nov 2026, 30 Nov 2026").assertExists()
        onNodeWithText("Wed").performClick()
        mainClock.advanceTimeBy(500)
        assertEquals(Repeat(2, RepeatUnit.Week, weekdays = listOf(1, 0, 3), weekStartsOn = 1), rule)
        assertEquals(listOf("2026-11-16", "2026-11-18", "2026-11-22"), nextOccurrences(rule, "2026-11-16", 3))
    }

    @Test
    fun keepsAMonthlyDayInsideShortMonthsAndCanMeanTheLastDay() {
        assertEquals(listOf("2026-01-31", "2026-02-28", "2026-03-31"), nextOccurrences(Repeat(1, RepeatUnit.Month), "2026-01-31", 3))
        assertEquals(listOf("2026-01-31", "2026-02-28"), nextOccurrences(Repeat(1, RepeatUnit.Month, day = -1), "2026-01-10", 2))
        assertEquals(listOf("2026-02-05", "2026-03-05"), nextOccurrences(Repeat(1, RepeatUnit.Month, day = 5), "2026-01-10", 2))
    }

    @Test
    fun landsALeapDayOnFeb28InOtherYearsAndStartsFromFrom() {
        assertEquals(listOf("2028-02-29", "2029-02-28"), nextOccurrences(Repeat(1, RepeatUnit.Year), "2028-02-29", 2))
        assertEquals(listOf("2026-06-05", "2026-07-05"), nextOccurrences(Repeat(1, RepeatUnit.Month, day = 5), "2026-01-05", 2, "2026-06-01"))
    }

    @Test
    fun findsDatesFarPastTheStartQuickly() {
        assertEquals(listOf("2026-10-06", "2026-10-07"), nextOccurrences(Repeat(1, RepeatUnit.Day), "2020-01-01", 2, "2026-10-06"))
        assertEquals(listOf("2026-10-14"), nextOccurrences(Repeat(2, RepeatUnit.Week), "2020-01-01", 1, "2026-10-06"))
    }
}
