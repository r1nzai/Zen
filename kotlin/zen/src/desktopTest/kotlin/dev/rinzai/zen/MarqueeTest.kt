package dev.rinzai.zen

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.marquee.Marquee
import dev.rinzai.zen.marquee.MarqueeTrigger
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class MarqueeTest {
    @Test
    fun eachLinkIsItsOwnAtRestAndMoving() = runComposeUiTest {
        mainClock.autoAdvance = false
        val heard = mutableListOf<String>()
        val artists = buildAnnotatedString {
            withLink(LinkAnnotation.Clickable("shashwat") { heard += "shashwat" }) { append("Shashwat Sachdev") }
            append(", ")
            withLink(LinkAnnotation.Clickable("arijit") { heard += "arijit" }) { append("Arijit Singh") }
        }
        setContent {
            ZenTheme {
                Box(Modifier.testTag("row").width(160.dp).clickable { heard += "row" }) {
                    Marquee(artists, trigger = MarqueeTrigger.Always)
                }
            }
        }
        fun clickAt(x: Int) {
            onNodeWithTag("row").performMouseInput { click(Offset(x.dp.toPx(), height / 2f)) }
            mainClock.advanceTimeBy(50)
        }
        mainClock.advanceTimeBy(100)
        clickAt(20)
        clickAt(148)
        // Well on its way to the end, the second name is where the first was.
        mainClock.advanceTimeBy(2800)
        clickAt(100)
        assertEquals(listOf("shashwat", "arijit", "arijit"), heard)
    }
}
