package dev.rinzai.zen

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.playerbar.PlayerBar
import dev.rinzai.zen.tabbar.TabBar
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class FixedOrderTest {
    @Test
    fun aBarShownLaterStaysUnderAFixedDeclaredAfterIt() = runComposeUiTest {
        mainClock.autoAdvance = false
        var show by mutableStateOf(false)
        var pressed = ""
        setContent {
            ZenTheme {
                if (show) PlayerBar { Box(Modifier.size(48.dp).clickable { pressed = "bar" }) }
                TabBar(hideFrom = null) { Box(Modifier.size(48.dp).clickable { pressed = "tab" }) }
                Fixed { Box(Modifier.fillMaxSize().clickable { pressed = "sheet" }) }
            }
        }
        mainClock.advanceTimeBy(100)
        show = true
        mainClock.advanceTimeBy(100)
        onRoot().performTouchInput { click(bottomLeft.copy(x = 24.dp.toPx(), y = bottom - 80.dp.toPx())) }
        mainClock.advanceTimeBy(100)
        assertEquals("sheet", pressed)
    }
}
