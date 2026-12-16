package dev.rinzai.zen

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.playerbar.PlayerBar
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class PlayerBarPlacementTest {
    @Test
    fun aNarrowedBarIsWhereItsModifierPutsItAndBesideItIsReached() = runComposeUiTest {
        mainClock.autoAdvance = false
        var pressed = false
        setContent {
            ZenTheme {
                Box(Modifier.size(800.dp, 400.dp)) {
                    // A sidebar's foot, under where a full-width bar would be.
                    Fixed { Box(Modifier.align(Alignment.BottomStart).size(200.dp, 120.dp).clickable { pressed = true }) }
                    PlayerBar(Modifier.padding(start = 300.dp, bottom = 12.dp).width(400.dp), label = "Now playing", shape = Zen.radii.xl, sides = Sides.All) {
                        Box(Modifier.size(40.dp))
                    }
                }
            }
        }
        mainClock.advanceTimeBy(200)
        val bar = onNodeWithContentDescription("Now playing").getBoundsInRoot()
        // Inside its 1dp border.
        assertTrue(bar.left in 300.dp..301.dp && bar.right in 699.dp..700.dp, "the bar spans ${bar.left}..${bar.right}")
        onRoot().performTouchInput { click(bottomLeft.copy(x = 20.dp.toPx(), y = bottom - 30.dp.toPx())) }
        mainClock.advanceTimeBy(100)
        assertEquals(true, pressed)
    }
}
