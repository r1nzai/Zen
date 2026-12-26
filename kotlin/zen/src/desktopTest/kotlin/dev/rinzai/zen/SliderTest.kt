package dev.rinzai.zen

import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.seekbar.SeekBar
import dev.rinzai.zen.slider.Rail
import dev.rinzai.zen.slider.Slider
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/* Handles travel to a value they're sent to, and are where the pointer is through a drag. */
@OptIn(ExperimentalTestApi::class)
class SliderTest {
    private val ms = 1_000_000L

    private fun assertNear(expected: Float, actual: Float, message: String? = null) =
        assertTrue(abs(expected - actual) < 1e-3f, "${message ?: ""} expected $expected, was $actual")

    @Test
    fun aSprungNumberFollowsItsSpringAndKeepsItsSpeed() {
        val one = Sprung(0f, Spring.Shape)
        one.send(1f, still = false)
        for (t in listOf(0, 16, 32, 48, 90)) one.step(t * ms)
        assertNear(Spring.Shape.transform(90f / Spring.Shape.ms), one.value)

        // Sent on halfway, it doesn't stop first: it gets further than one that sets off from there.
        val rested = Sprung(one.value, Spring.Shape)
        one.send(2f, still = false)
        rested.send(2f, still = false)
        rested.step(90 * ms)
        one.step(120 * ms)
        rested.step(120 * ms)
        assertTrue(one.value > rested.value + 0.1f, "${one.value} against ${rested.value}")

        one.step(2000 * ms)
        assertEquals(2f, one.value)
        assertFalse(one.moving)
    }

    @Test
    fun aHandleTravelsToANewPlaceAndFollowsADragExactly() {
        val rail = Rail(1)
        rail.follow(0, 0.2f)
        assertEquals(0.2f, rail.shown(0, 0.2f), "where it is from the first")
        rail.follow(0, 0.8f)
        assertNear(0.2f, rail.shown(0, 0.8f), "it sets off")
        rail.step(0)
        rail.step(50 * ms)
        val onTheWay = rail.shown(0, 0.8f)
        assertTrue(onTheWay in 0.3f..0.7f, "$onTheWay")

        // A drag taking over moves it by as much as the pointer went, and it still catches up.
        rail.place(0, 0.85f)
        rail.follow(0, 0.85f)
        assertNear(onTheWay + 0.05f, rail.shown(0, 0.85f))
        rail.step(2000 * ms)
        assertEquals(0.85f, rail.shown(0, 0.85f))
        assertFalse(rail.moving)
    }

    @Test
    fun withReducedMotionEverythingChangesAtOnce() {
        val rail = Rail(1)
        rail.still = true
        rail.follow(0, 0.2f)
        rail.follow(0, 0.8f)
        rail.use(on = true, held = 0)
        assertEquals(0.8f, rail.shown(0, 0.8f))
        assertEquals(1f, rail.use)
        assertEquals(1f, rail.held(0))
        assertFalse(rail.moving)
    }

    /** Drags the slider called `label`, 220dp wide, from `from` to each of `to` dp along it, and lets go. */
    private fun ComposeUiTest.drag(label: String, from: Float, vararg to: Float) {
        onNodeWithContentDescription(label).performMouseInput {
            fun at(x: Float) = Offset(x.dp.toPx(), height / 2f)
            moveTo(at(from))
            press()
            for (x in to) moveTo(at(x))
            release()
        }
        mainClock.advanceTimeBy(300)
    }

    @Test
    fun aSliderPickedUpOffItsCentreIsDraggedFromThere() = runComposeUiTest {
        mainClock.autoAdvance = false
        var value by mutableStateOf(50f)
        val commits = mutableListOf<Float>()
        setContent { ZenTheme { Slider(value, { value = it }, Modifier.width(220.dp), onValueCommit = { commits += it }, label = "Volume") } }
        mainClock.advanceTimeBy(300)
        // 6dp right of the centre: 20dp on is ten steps, not thirteen.
        drag("Volume", 116f, 136f)
        assertEquals(60f, value)
        drag("Volume", 30f, 400f)
        assertEquals(listOf(60f, 100f), commits)
    }

    @Test
    fun aSeekBarSeeksOnceLetGoAndShowsItsBubbleMeanwhile() = runComposeUiTest {
        mainClock.autoAdvance = false
        val seeks = mutableListOf<Double>()
        setContent { ZenTheme { SeekBar(0.0, 200.0, { seeks += it }, Modifier.width(400.dp), label = "Seek") } }
        mainClock.advanceTimeBy(300)
        val bar = onNodeWithContentDescription("Seek")
        bar.performMouseInput {
            moveTo(Offset(width / 4f, height / 2f))
            press()
        }
        mainClock.advanceTimeBy(300)
        bar.assertIsDisplayed()
        bar.performMouseInput { moveTo(Offset(width / 2f, height / 2f)) }
        mainClock.advanceTimeBy(300)
        assertEquals(emptyList(), seeks)
        bar.performMouseInput { release() }
        mainClock.advanceTimeBy(300)
        assertEquals(1, seeks.size)
        assertNear(100f, seeks.single().toFloat())
    }
}
