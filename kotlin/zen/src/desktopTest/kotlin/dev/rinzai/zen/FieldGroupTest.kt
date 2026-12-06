package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.field.Field
import dev.rinzai.zen.radiocards.RadioCards
import dev.rinzai.zen.radiogroup.RadioGroup
import dev.rinzai.zen.segmented.Segmented
import dev.rinzai.zen.togglegroup.ToggleGroup
import dev.rinzai.zen.togglegroup.ToggleGroupItem
import dev.rinzai.zen.togglegroup.rememberToggleGroupState
import kotlin.test.Test
import kotlin.test.assertEquals

/* A group of controls in a Field is named by the Field's label, and carries its error, as on the web. */
@OptIn(ExperimentalTestApi::class)
class FieldGroupTest {
    @Test
    fun aGroupInAFieldIsNamedByItAndCarriesItsError() = runComposeUiTest {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        var error by mutableStateOf<String?>(null)
        setContent {
            ZenTheme {
                Column {
                    Field("Plan", error = error) { RadioGroup<String>(null, {}) { Radio("free") { Text("Free") } } }
                    Field("Palette", error = error) { RadioCards<String>(null, {}) { RadioCard("violet") { Text("Violet") } } }
                    Field("View", error = error) { Segmented<String>(null, {}) { SegmentedItem("list") { Text("List") } } }
                    Field("Filters", error = error) {
                        ToggleGroup(rememberToggleGroupState(multiple = true)) { ToggleGroupItem("paid") { Text("Paid") } }
                    }
                }
            }
        }
        val groups = listOf("Plan", "Palette", "View", "Filters")
        fun errors(): List<String?> {
            mainClock.advanceTimeBy(100)
            return groups.map { onNodeWithContentDescription(it).fetchSemanticsNode().config.getOrNull(SemanticsProperties.Error) }
        }
        assertEquals(listOf(null, null, null, null), errors())
        error = "Pick one."
        assertEquals(List(4) { "Pick one." }, errors())
    }
}
