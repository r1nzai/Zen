package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.filterbar.FilterBar
import dev.rinzai.zen.filterbar.FilterChip
import dev.rinzai.zen.taginput.TagInput
import kotlin.test.Test

@OptIn(ExperimentalTestApi::class)
class FilterBarTest {
    private fun ComposeUiTest.filters(initial: List<String>) {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        var on by mutableStateOf(initial)
        setContent {
            ZenTheme {
                Column {
                    FilterBar(on, onClear = { on = emptyList() }) { f -> FilterChip(f, { on = on - f }) }
                    Button({}) { Text("After") }
                }
            }
        }
        mainClock.advanceTimeBy(300)
    }

    private fun ComposeUiTest.press(name: String) {
        val node = if (name == "Clear all") onNodeWithText(name) else onNodeWithContentDescription(name)
        node.requestFocus()
        node.performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(600)
    }

    @Test
    fun namesEachXAfterItsFilter() = runComposeUiTest {
        filters(listOf("Amount: $50–$500"))
        onNodeWithContentDescription("Remove Amount: $50–$500").assertExists()
    }

    @Test
    fun handsFocusToTheXNowInItsPlaceElseTheOneBeforeElseToWhatFollowsTheBar() = runComposeUiTest {
        filters(listOf("A", "B", "C"))
        press("Remove B")
        onNodeWithContentDescription("Remove C").assertIsFocused()
        press("Remove C")
        onNodeWithContentDescription("Remove A").assertIsFocused()
        press("Remove A")
        onNodeWithText("After").assertIsFocused()
    }

    @Test
    fun handsFocusFromClearAllToWhatFollowsTheBar() = runComposeUiTest {
        filters(listOf("A", "B"))
        press("Clear all")
        onNodeWithText("After").assertIsFocused()
    }

    @Test
    fun tagInputHandsFocusFromARemovedXToTheNextElseTheOneBeforeElseTheField() = runComposeUiTest {
        mainClock.autoAdvance = false
        var tags by mutableStateOf(listOf("a", "b", "c"))
        setContent { ZenTheme { TagInput(tags, { tags = it }, label = "Labels") } }
        mainClock.advanceTimeBy(300)
        press("Remove b")
        onNodeWithContentDescription("Remove c").assertIsFocused()
        press("Remove c")
        onNodeWithContentDescription("Remove a").assertIsFocused()
        press("Remove a")
        onNode(hasSetTextAction()).assertIsFocused()
    }
}
