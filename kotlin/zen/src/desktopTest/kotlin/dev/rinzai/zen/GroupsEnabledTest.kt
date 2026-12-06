package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.radiocards.RadioCards
import dev.rinzai.zen.segmented.Segmented
import kotlin.test.Test

/* Segmented and RadioCards turn every option off with enabled = false, as RadioGroup does. */
@OptIn(ExperimentalTestApi::class)
class GroupsEnabledTest {
    @Test
    fun aDisabledGroupTurnsEveryOptionOff() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Column {
                    Segmented<String>(null, {}, enabled = false) { SegmentedItem("list") { Text("List") } }
                    RadioCards<String>(null, {}, enabled = false) { RadioCard("violet") { Text("Violet") } }
                }
            }
        }
        mainClock.advanceTimeBy(100)
        onNodeWithText("List").assertIsNotEnabled()
        onNodeWithText("Violet").assertIsNotEnabled()
    }
}
