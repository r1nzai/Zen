package dev.rinzai.zen

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.tabbar.TabBar
import dev.rinzai.zen.tabbar.TabBarItem
import dev.rinzai.zen.icons.Icons
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class BarHeightTest {
    @Test
    fun aTabBarHiddenByWideningLeavesNoHeightBehind() = runComposeUiTest {
        mainClock.autoAdvance = false
        var width by mutableStateOf(400.dp)
        var tabBar: Dp = (-1).dp
        setContent {
            Box(Modifier.width(width).height(600.dp)) {
                ZenTheme {
                    TabBar { TabBarItem("Home", Icons.ArrowLeft, {}) }
                    tabBar = Zen.frame.tabBarHeight
                }
            }
        }
        mainClock.advanceTimeBy(200)
        assertTrue(tabBar > 0.dp, "shown: $tabBar")
        width = 1280.dp
        mainClock.advanceTimeBy(200)
        assertEquals(0.dp, tabBar)
    }
}
