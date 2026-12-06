package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.accordion.Accordion
import dev.rinzai.zen.accordion.AccordionContent
import dev.rinzai.zen.accordion.AccordionItem
import dev.rinzai.zen.accordion.AccordionTrigger
import dev.rinzai.zen.togglegroup.ToggleGroup
import dev.rinzai.zen.togglegroup.ToggleGroupItem
import kotlin.test.Test
import kotlin.test.assertEquals

/* Accordion and ToggleGroup take a value and onValueChange, as Tabs and the web's do, besides a state. */
@OptIn(ExperimentalTestApi::class)
class ControlledGroupsTest {
    @Test
    fun accordionAndToggleGroupFollowAValueTheyAreGiven() = runComposeUiTest {
        mainClock.autoAdvance = false
        var open by mutableStateOf(setOf("a"))
        var pressed by mutableStateOf(emptySet<String>())
        val heard = mutableListOf<Set<String>>()
        setContent {
            ZenTheme {
                Column {
                    Accordion(open, { heard += it; open = it }) {
                        AccordionItem("a") { AccordionTrigger { Text("Alpha") }; AccordionContent { Text("A body") } }
                        AccordionItem("b") { AccordionTrigger { Text("Beta") }; AccordionContent { Text("B body") } }
                    }
                    ToggleGroup(pressed, { pressed = it }, multiple = true) {
                        ToggleGroupItem("paid") { Text("Paid") }
                        ToggleGroupItem("due") { Text("Due") }
                    }
                }
            }
        }
        mainClock.advanceTimeBy(100)
        onNodeWithText("Beta").performClick()
        mainClock.advanceTimeBy(500)
        assertEquals(listOf(setOf("b")), heard)
        onNodeWithText("Paid").performClick()
        onNodeWithText("Due").performClick()
        mainClock.advanceTimeBy(100)
        assertEquals(setOf("paid", "due"), pressed)
        pressed = emptySet()
        mainClock.advanceTimeBy(100)
        onNodeWithText("Due").performClick()
        mainClock.advanceTimeBy(100)
        assertEquals(setOf("due"), pressed)
    }
}
