package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.combobox.Combobox
import dev.rinzai.zen.combobox.ComboboxEmpty
import dev.rinzai.zen.combobox.ComboboxList
import dev.rinzai.zen.combobox.ComboboxPopup
import dev.rinzai.zen.combobox.ComboboxSearch
import dev.rinzai.zen.combobox.ComboboxTrigger
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class ComboboxTest {
    @Test
    fun saysWhatIsSearchedForSoTheItemsCanComeFromElsewhere() = runComposeUiTest {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        val asked = mutableListOf<String>()
        // null while a search is on its way.
        var found by mutableStateOf<List<String>?>(emptyList())
        setContent {
            ZenTheme {
                Combobox(found ?: emptyList(), null, {}, filter = { _, _ -> true }, onQueryChange = {
                    asked += it
                    found = null
                }) {
                    ComboboxTrigger(label = "Place")
                    ComboboxPopup {
                        ComboboxSearch()
                        ComboboxList<String> { ComboboxEmpty { Text(if (found != null) "No places" else "Searching…") } }
                    }
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val trigger = onNodeWithContentDescription("Place")
        trigger.requestFocus()
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        val search = onNodeWithContentDescription("Search options")
        search.performTextReplacement("nyc")
        mainClock.advanceTimeBy(300)
        assertEquals(listOf("nyc"), asked)
        onNodeWithText("Searching…").assertExists()
        found = listOf("New York")
        mainClock.advanceTimeBy(300)
        onNodeWithText("New York").assertExists()
        search.performKeyInput { pressKey(Key.Escape) }
        mainClock.advanceTimeBy(500)
        assertEquals(listOf("nyc", ""), asked)
    }

    @Test
    fun saysTheListIsEmptyBeforeAnythingIsTyped() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Combobox(emptyList<String>(), null, {}) {
                    ComboboxTrigger(label = "Payee")
                    ComboboxPopup {
                        ComboboxSearch()
                        ComboboxList<String> { ComboboxEmpty { Text("Type to search") } }
                    }
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val trigger = onNodeWithContentDescription("Payee")
        trigger.requestFocus()
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Type to search").assertExists()
    }

    @Test
    fun removingAChipPutsFocusBackOnTheField() = runComposeUiTest {
        mainClock.autoAdvance = false
        var chosen by mutableStateOf(listOf("Food", "Rent"))
        setContent {
            ZenTheme {
                Combobox(listOf("Food", "Rent", "Travel"), chosen, { chosen = it }) {
                    ComboboxTrigger(label = "Tags")
                    ComboboxPopup {
                        ComboboxSearch()
                        ComboboxList<String>()
                    }
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val remove = onNodeWithContentDescription("Remove Food")
        remove.requestFocus()
        remove.performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(500)
        assertEquals(listOf("Rent"), chosen)
        onNodeWithContentDescription("Search options").assertDoesNotExist()
        onNodeWithContentDescription("Tags").assertIsFocused()
    }
}
