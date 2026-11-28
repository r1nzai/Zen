package dev.rinzai.zen

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.combobox.Combobox
import dev.rinzai.zen.combobox.ComboboxTrigger
import dev.rinzai.zen.datepicker.DatePicker
import dev.rinzai.zen.field.Field
import dev.rinzai.zen.input.Input
import dev.rinzai.zen.input.InputGroup
import dev.rinzai.zen.input.InputGroupInput
import dev.rinzai.zen.monthpicker.MonthPicker
import dev.rinzai.zen.select.Select
import dev.rinzai.zen.select.SelectItem
import dev.rinzai.zen.taginput.TagInput
import dev.rinzai.zen.textarea.Textarea
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class FieldErrorTest {
    private val labels = listOf("Payee", "Note", "Category", "Account", "Due", "Month", "Labels", "Amount")

    @Test
    fun everyControlInAFieldWithAnErrorHasARedBorder() = runComposeUiTest {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        var error by mutableStateOf<String?>(null)
        setContent {
            ZenTheme {
                // Two columns: one would run past the bottom of the 768px window.
                Row(Modifier.padding(16.dp).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                        Field("Payee", error = error) { Input("", {}) }
                        Field("Note", error = error) { Textarea("", {}) }
                        Field("Category", error = error) { Select(null, {}) { SelectItem("rent", "Rent") } }
                        Field("Account", error = error) { Combobox(listOf("Checking"), null, {}) { ComboboxTrigger() } }
                    }
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                        Field("Due", error = error) { DatePicker(null, {}) }
                        Field("Month", error = error) { MonthPicker(null, {}) }
                        Field("Labels", error = error) { TagInput(emptyList(), {}) }
                        Field("Amount", error = error) { InputGroup { InputGroupInput("", {}) } }
                    }
                }
            }
        }
        // Whether the field's border, just above (or at) the top of its control, is red.
        fun red(): List<String> {
            mainClock.advanceTimeBy(500)
            val image = onRoot().captureToImage().toPixelMap()
            return labels.filter { label ->
                val bounds = onNodeWithContentDescription(label).fetchSemanticsNode().boundsInRoot
                val x = bounds.center.x.toInt()
                (0..12).any { up ->
                    val c = image[x, (bounds.top.toInt() - up).coerceAtLeast(0)]
                    c.red > 0.5f && c.red > c.green * 1.6f && c.red > c.blue * 1.6f
                }
            }
        }
        assertEquals(emptyList(), red())
        error = "Required."
        assertEquals(labels, red())
    }
}
