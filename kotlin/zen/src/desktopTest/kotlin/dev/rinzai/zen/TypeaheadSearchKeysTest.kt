package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.test.withKeyDown
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.Modifier
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.combobox.Combobox
import dev.rinzai.zen.combobox.ComboboxList
import dev.rinzai.zen.combobox.ComboboxPopup
import dev.rinzai.zen.combobox.ComboboxSearch
import dev.rinzai.zen.combobox.ComboboxTrigger
import dev.rinzai.zen.commandpalette.CommandItem
import dev.rinzai.zen.commandpalette.CommandPalette
import dev.rinzai.zen.menu.MenuContent
import dev.rinzai.zen.menu.MenuItem
import dev.rinzai.zen.menu.MenuSub
import dev.rinzai.zen.menu.MenuSubContent
import dev.rinzai.zen.menu.MenuSubTrigger
import dev.rinzai.zen.menu.Menubar
import dev.rinzai.zen.menu.MenubarTrigger
import dev.rinzai.zen.menu.menuTrigger
import dev.rinzai.zen.menu.rememberMenuState
import dev.rinzai.zen.seekbar.SeekBar
import dev.rinzai.zen.select.Select
import dev.rinzai.zen.select.SelectItem
import dev.rinzai.zen.toolbar.Toolbar
import kotlin.test.Test
import kotlin.test.assertEquals

/** Typing to find an option, searching a list and the arrow keys, as native controls and the web library answer them. */
@OptIn(ExperimentalTestApi::class)
class TypeaheadSearchKeysTest {
    // The typing stops: the next key starts a new search.
    private fun pause() = Thread.sleep(800)

    private fun ComposeUiTest.type(keys: List<Key>) {
        onRoot().performKeyInput { keys.forEach { pressKey(it) } }
        mainClock.advanceTimeBy(100)
    }

    @Test
    fun selectTypingTheSameLetterAgainMovesOnToTheNextOptionStartingWithIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<String?>(null)
        setContent {
            ZenTheme {
                Select(value, { value = it }, label = "Fruit") {
                    SelectItem("apple", "Apple")
                    SelectItem("banana", "Banana")
                    SelectItem("blueberry", "Blueberry")
                    SelectItem("cherry", "Cherry")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val trigger = onNodeWithContentDescription("Fruit")
        trigger.requestFocus()
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        type(listOf(Key.B, Key.B, Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("blueberry", value)
        // After a pause, the same letter moves on from the option it's on, round to the first.
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        pause()
        type(listOf(Key.B, Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("banana", value)
        value = null
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        type(listOf(Key.B))
        pause()
        type(listOf(Key.B, Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("blueberry", value)
    }

    @Test
    fun selectSpaceWhileTypingIsPartOfTheSearchNotAChoice() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<String?>(null)
        setContent {
            ZenTheme {
                Select(value, { value = it }, label = "Country") {
                    SelectItem("ae", "United Arab Emirates")
                    SelectItem("gb", "United Kingdom")
                    SelectItem("us", "United States")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val trigger = onNodeWithContentDescription("Country")
        trigger.requestFocus()
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        type(listOf(Key.U, Key.N, Key.I, Key.T, Key.E, Key.D, Key.Spacebar, Key.K))
        assertEquals(null, value)
        // Once the typing has stopped, Space chooses.
        pause()
        type(listOf(Key.Spacebar))
        mainClock.advanceTimeBy(500)
        assertEquals("gb", value)
    }

    @Test
    fun selectTypingMatchesWhateverTheCaseAndAccents() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf<String?>(null)
        setContent {
            ZenTheme {
                Select(value, { value = it }, label = "Place") {
                    SelectItem("ist", "İstanbul")
                    SelectItem("istria", "Istria")
                    SelectItem("cafe", "Café")
                    SelectItem("cafeteria", "Cafeteria")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        val trigger = onNodeWithContentDescription("Place")
        trigger.requestFocus()
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        type(listOf(Key.C, Key.A, Key.F, Key.E, Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("cafe", value)
        trigger.performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        pause()
        type(listOf(Key.I, Key.S, Key.T, Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("ist", value)
    }

    @Test
    fun menuTypingCyclesAndASpaceWhileTypingDoesNotPressTheItem() = runComposeUiTest {
        mainClock.autoAdvance = false
        var chosen by mutableStateOf<String?>(null)
        setContent {
            ZenTheme {
                val menu = rememberMenuState()
                Button({ menu.toggle() }, Modifier.menuTrigger(menu)) { Text("Pick") }
                MenuContent(menu) {
                    for (name in listOf("Apple", "Banana", "Blueberry", "United Arab Emirates", "United Kingdom")) {
                        MenuItem({ chosen = name }, label = name) { Text(name) }
                    }
                }
            }
        }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Pick").requestFocus()
        onRoot().performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        type(listOf(Key.B, Key.B))
        type(listOf(Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("Blueberry", chosen)
        onNodeWithText("Pick").requestFocus()
        onRoot().performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(500)
        pause()
        type(listOf(Key.U, Key.N, Key.I, Key.T, Key.E, Key.D, Key.Spacebar, Key.K))
        assertEquals("Blueberry", chosen)
        type(listOf(Key.Enter))
        mainClock.advanceTimeBy(500)
        assertEquals("United Kingdom", chosen)
    }

    @Test
    fun commandPaletteSearchMatchesWhateverTheCaseAndAccentsByTheLocalesRules() = runComposeUiTest {
        mainClock.autoAdvance = false
        val places = listOf("İstanbul", "Café", "Işık").map { CommandItem(it, {}) }
        var locale by mutableStateOf("en-US")
        setContent {
            ZenTheme { LocaleProvider(locale) { CommandPalette(true, {}, places, label = "Places") } }
        }
        mainClock.advanceTimeBy(500)
        val input = onNode(hasContentDescription("Places") and hasSetTextAction())
        fun found(query: String): List<String> {
            input.performTextReplacement(query)
            mainClock.advanceTimeBy(300)
            return places.map { it.label }.filter { onAllNodesWithText(it).fetchSemanticsNodes().isNotEmpty() }
        }
        assertEquals(listOf("İstanbul"), found("istanbul"))
        assertEquals(listOf("Café"), found("cafe"))
        assertEquals(listOf("Café"), found("CAFÉ"))
        // In Turkish, I is the capital of a dotless ı.
        locale = "tr"
        assertEquals(listOf("Işık"), found("ışık"))
    }

    @Test
    fun comboboxFindsItemsWhateverTheCaseAndAccents() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Combobox(listOf("İstanbul", "Café", "Caen"), null, {}) {
                    ComboboxTrigger(label = "Place")
                    ComboboxPopup {
                        ComboboxSearch()
                        ComboboxList<String>()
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
        search.performTextReplacement("cafe")
        mainClock.advanceTimeBy(300)
        onNodeWithText("Café").assertExists()
        onNodeWithText("Caen").assertDoesNotExist()
        search.performTextReplacement("istanbul")
        mainClock.advanceTimeBy(300)
        onNodeWithText("İstanbul").assertExists()
        onNodeWithText("Café").assertDoesNotExist()
    }

    @Test
    fun toolbarLeavesArrowsWithAltCtrlOrMetaAlone() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Toolbar(label = "Bar") {
                    Button({}) { Text("One") }
                    Button({}) { Text("Two") }
                }
            }
        }
        mainClock.advanceTimeBy(500)
        onNodeWithText("One").requestFocus()
        mainClock.advanceTimeBy(100)
        for (modifier in listOf(Key.AltLeft, Key.CtrlLeft, Key.MetaLeft)) {
            onRoot().performKeyInput { withKeyDown(modifier) { pressKey(Key.DirectionRight) } }
            mainClock.advanceTimeBy(100)
            onNodeWithText("One").assertIsFocused()
        }
        // Shift still moves, as in a radio group.
        onRoot().performKeyInput { withKeyDown(Key.ShiftLeft) { pressKey(Key.DirectionRight) } }
        mainClock.advanceTimeBy(100)
        onNodeWithText("Two").assertIsFocused()
    }

    @Test
    fun menubarLeavesArrowsWithAltCtrlOrMetaAloneMenusOpenOrNot() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Menubar(label = "Ledger") {
                    val file = rememberMenuState()
                    MenubarTrigger(file) { Text("File") }
                    MenuContent(file) { MenuItem({}) { Text("New entry") } }
                    val edit = rememberMenuState()
                    MenubarTrigger(edit) { Text("Edit") }
                    MenuContent(edit) { MenuItem({}) { Text("Undo") } }
                }
            }
        }
        mainClock.advanceTimeBy(100)
        onNodeWithText("File").requestFocus()
        for (modifier in listOf(Key.AltLeft, Key.CtrlLeft, Key.MetaLeft)) {
            onRoot().performKeyInput { withKeyDown(modifier) { pressKey(Key.DirectionRight) } }
            mainClock.advanceTimeBy(100)
            onNodeWithText("File").assertIsFocused()
        }
        onRoot().performKeyInput { pressKey(Key.DirectionDown) }
        mainClock.advanceTimeBy(400)
        onNodeWithText("New entry").assertIsFocused()
        for (modifier in listOf(Key.AltLeft, Key.CtrlLeft, Key.MetaLeft)) {
            onRoot().performKeyInput { withKeyDown(modifier) { pressKey(Key.DirectionRight) } }
            mainClock.advanceTimeBy(400)
            onNodeWithText("New entry").assertIsFocused()
            onNodeWithText("Undo").assertDoesNotExist()
        }
    }

    @Test
    fun submenuLeavesArrowsWithAltCtrlOrMetaAlone() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                val menu = rememberMenuState()
                Button({ menu.toggle() }, Modifier.menuTrigger(menu)) { Text("Actions") }
                MenuContent(menu) {
                    MenuItem({}, label = "Edit") { Text("Edit") }
                    MenuSub {
                        MenuSubTrigger(label = "Share")
                        MenuSubContent { MenuItem({}, label = "Email") { Text("Email") } }
                    }
                }
            }
        }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Actions").requestFocus()
        onRoot().performKeyInput { pressKey(Key.DirectionUp) }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Share").assertIsFocused()
        for (modifier in listOf(Key.AltLeft, Key.CtrlLeft, Key.MetaLeft)) {
            onRoot().performKeyInput { withKeyDown(modifier) { pressKey(Key.DirectionRight) } }
            mainClock.advanceTimeBy(500)
            onNodeWithText("Email").assertDoesNotExist()
        }
        onRoot().performKeyInput { pressKey(Key.DirectionRight) }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Email").assertIsFocused()
        for (modifier in listOf(Key.AltLeft, Key.CtrlLeft, Key.MetaLeft)) {
            onRoot().performKeyInput { withKeyDown(modifier) { pressKey(Key.DirectionLeft) } }
            mainClock.advanceTimeBy(500)
            onNodeWithText("Email").assertIsFocused()
        }
    }

    @Test
    fun seekBarLeavesArrowsWithAltCtrlOrMetaToTheSliderUnderIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        val seeks = mutableListOf<Double>()
        setContent {
            ZenTheme { SeekBar(42.0, 187.0, { seeks += it }, label = "Seek") }
        }
        mainClock.advanceTimeBy(500)
        val slider = onNodeWithContentDescription("Seek")
        slider.requestFocus()
        slider.performKeyInput { withKeyDown(Key.AltLeft) { pressKey(Key.DirectionRight) } }
        mainClock.advanceTimeBy(100)
        // Not its own 5 seconds: the slider's hundredth of the length, as Chrome's range input steps.
        assertEquals(1, seeks.size)
        assertEquals(42 + 1.87, seeks[0], 0.01)
    }
}
