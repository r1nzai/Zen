package dev.rinzai.zen

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.colorpicker.ColorPanel
import dev.rinzai.zen.colorpicker.ColorPicker
import kotlin.test.Test

/* A colour is read once, as the picker keeps it: lower-case, and opaque without alpha. */
@OptIn(ExperimentalTestApi::class)
class ColorPickerTest {
    @Test
    fun pickerShowsItsValueAsItKeepsIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { ColorPicker("#FF000080", {}, label = "Colour") } }
        mainClock.advanceTimeBy(100)
        onNodeWithText("#ff0000").assertExists()
    }

    @Test
    fun panelOpensOnItsValueAsItKeepsIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { ColorPanel("#FF000080", {}) } }
        mainClock.advanceTimeBy(100)
        onNode(hasSetTextAction()).assertTextEquals("#ff0000")
    }
}
