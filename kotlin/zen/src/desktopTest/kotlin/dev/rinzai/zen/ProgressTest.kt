package dev.rinzai.zen

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.meter.Meter
import dev.rinzai.zen.progressring.ProgressRing
import dev.rinzai.zen.sparkline.Sparkline
import kotlin.test.Test
import kotlin.test.assertEquals

/** ProgressRing, Meter and Sparkline show and report what they're given, numbers or not. */
@OptIn(ExperimentalTestApi::class)
class ProgressTest {
    private val progress = SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)

    @Test
    fun aRingOfNoNumberIsEmpty() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { ProgressRing(0f / 0f, "Goal") } }
        assertEquals(0f, onNode(progress).fetchSemanticsNode().config[SemanticsProperties.ProgressBarRangeInfo].current)
    }

    @Test
    fun aMeterBelowZeroReportsNone() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { Meter(-5.0, label = "Spent") } }
        assertEquals(0f, onNode(progress).fetchSemanticsNode().config[SemanticsProperties.ProgressBarRangeInfo].current)
    }

    @Test
    fun aMeterOfNoNumberIsEmpty() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { Meter(Double.NaN, max = 200.0, label = "Spent") } }
        assertEquals(0f, onNode(progress).fetchSemanticsNode().config[SemanticsProperties.ProgressBarRangeInfo].current)
    }

    @Test
    fun aSparklineLeavesAGapForNoNumberAndSaysHowTheNumbersMoved() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent { ZenTheme { Sparkline(listOf(10.0, Double.NaN, 30.0, 20.0, Double.POSITIVE_INFINITY)) } }
        mainClock.advanceTimeBy(100)
        onNodeWithContentDescription("From 10 to 20").assertExists()
    }
}
