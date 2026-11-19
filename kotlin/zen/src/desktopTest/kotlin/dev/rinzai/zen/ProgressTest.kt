package dev.rinzai.zen

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.meter.Meter
import dev.rinzai.zen.progressring.ProgressRing
import kotlin.test.Test
import kotlin.test.assertEquals

/** ProgressRing and Meter report a value within their range, whatever they're given. */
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
}
