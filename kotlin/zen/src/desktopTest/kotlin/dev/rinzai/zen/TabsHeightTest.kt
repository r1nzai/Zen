package dev.rinzai.zen

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.tabs.Tab
import dev.rinzai.zen.tabs.TabList
import dev.rinzai.zen.tabs.TabPanel
import dev.rinzai.zen.tabs.Tabs
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class TabsHeightTest {
    @Test
    fun givenAHeightThePanelFillsWhatTheTabListLeaves() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Box(Modifier.size(400.dp, 300.dp)) {
                    Tabs("a", {}, Modifier.fillMaxSize().testTag("tabs")) {
                        TabList { Tab("a") { Text("Lyrics") }; Tab("b") { Text("Up next") } }
                        TabPanel("a") { Box(Modifier.fillMaxWidth().weight(1f).testTag("fill")) }
                    }
                }
            }
        }
        mainClock.advanceTimeBy(200)
        val tabs = onNodeWithTag("tabs").getBoundsInRoot()
        val fill = onNodeWithTag("fill").getBoundsInRoot()
        assertEquals(tabs.bottom, fill.bottom)
    }
}
