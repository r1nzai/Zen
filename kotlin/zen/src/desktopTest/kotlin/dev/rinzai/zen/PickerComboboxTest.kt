package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.test.withKeyDown
import dev.rinzai.zen.colorpicker.ColorPicker
import dev.rinzai.zen.datepicker.DatePicker
import dev.rinzai.zen.datepicker.DateRangePicker
import dev.rinzai.zen.monthpicker.MonthPicker
import dev.rinzai.zen.select.Select
import dev.rinzai.zen.select.SelectItem
import kotlin.test.Test
import kotlin.test.assertEquals

/** Select and the date and month pickers are comboboxes, as on the web: a dropdown list that says whether it's open. */
@OptIn(ExperimentalTestApi::class)
class PickerComboboxTest {
    private val dropdown = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.DropdownList)
    private val collapsed = SemanticsMatcher.keyIsDefined(SemanticsActions.Expand) and
        SemanticsMatcher.keyNotDefined(SemanticsActions.Collapse)
    private val expanded = SemanticsMatcher.keyIsDefined(SemanticsActions.Collapse) and
        SemanticsMatcher.keyNotDefined(SemanticsActions.Expand)

    private fun ComposeUiTest.press(node: SemanticsNodeInteraction, key: Key, alt: Boolean = false) {
        node.performKeyInput { if (alt) withKeyDown(Key.AltLeft) { pressKey(key) } else pressKey(key) }
        mainClock.advanceTimeBy(500)
    }

    @Test
    fun selectKeepsFocusWhileOpenAndTakesTheKeysAsAnApgSelectOnlyCombobox() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<String?>("rent")
        setContent {
            ZenTheme {
                Select(value, { value = it }, label = "Category") {
                    SelectItem("groceries", "Groceries")
                    SelectItem("rent", "Rent")
                    SelectItem("travel", "Travel", enabled = false)
                    SelectItem("health", "Health")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val trigger = onNodeWithContentDescription("Category")
        trigger.assert(dropdown).assert(collapsed)
        trigger.requestFocus()
        mainClock.advanceTimeBy(500)
        // Space opens on the chosen option; focus stays; ArrowDown skips the disabled one; Tab chooses.
        press(trigger, Key.Spacebar)
        trigger.assert(expanded).assertIsFocused()
        press(trigger, Key.DirectionDown)
        press(trigger, Key.Tab)
        assertEquals("health", value)
        trigger.assert(collapsed)
        // Closed, Home opens on the first; Alt+ArrowUp chooses and closes.
        trigger.requestFocus()
        mainClock.advanceTimeBy(500)
        press(trigger, Key.MoveHome)
        trigger.assert(expanded)
        press(trigger, Key.DirectionUp, alt = true)
        assertEquals("groceries", value)
        trigger.assert(collapsed).assertIsFocused()
        // Typing on the closed field opens it on the match; Enter chooses.
        press(trigger, Key.H)
        trigger.assert(expanded)
        press(trigger, Key.Enter)
        assertEquals("health", value)
        // Escape closes without choosing, focus staying.
        press(trigger, Key.DirectionDown, alt = true)
        press(trigger, Key.DirectionUp)
        press(trigger, Key.Escape)
        assertEquals("health", value)
        trigger.assert(collapsed).assertIsFocused()
    }

    @Test
    fun theDateAndMonthPickersAreDropdownsThatArrowDownOpens() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Column {
                    DatePicker("2026-09-30", {}, locale = "en-US", label = "Due")
                    DateRangePicker(null, {}, locale = "en-US", label = "Trip")
                    MonthPicker("2026-09", {}, locale = "en-US", label = "Month")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        for (name in listOf("Due", "Trip", "Month")) {
            val trigger = onNodeWithContentDescription(name)
            trigger.assert(dropdown).assert(collapsed)
            trigger.requestFocus()
            mainClock.advanceTimeBy(500)
            press(trigger, Key.DirectionDown)
            trigger.assert(expanded)
            press(trigger, Key.Escape)
        }
    }

    @Test
    fun theColorPickerStaysAButton() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { ColorPicker("#7c3aed", {}, label = "Colour") } }
        mainClock.advanceTimeBy(500)
        onNodeWithContentDescription("Colour")
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
            .assert(collapsed)
    }
}
