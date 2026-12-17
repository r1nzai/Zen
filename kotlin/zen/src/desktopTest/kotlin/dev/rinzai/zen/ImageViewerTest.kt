package dev.rinzai.zen

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.imageviewer.ImageViewer
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class ImageViewerTest {
    private class Square(side: Float) : Painter() {
        override val intrinsicSize = Size(side, side)
        override fun DrawScope.onDraw() = drawRect(Color.Magenta)
    }

    private fun viewer(side: Float, test: androidx.compose.ui.test.ComposeUiTest.(open: () -> Boolean, closes: () -> Int) -> Unit) = runComposeUiTest {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        var open by mutableStateOf(false)
        var closes = 0
        setContent {
            ZenTheme {
                Box(Modifier.fillMaxSize()) {
                    Button(onClick = { open = true }) { Text("Show the cover") }
                    ImageViewer(open, { open = it; if (!it) closes++ }, Square(side), "Aurora, by Halcyon Drift")
                }
            }
        }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Show the cover").performClick()
        mainClock.advanceTimeBy(500)
        test({ open }, { closes })
    }

    @Test
    fun opensAsADialogNamedByThePictureWithFocusOnCloseAndGivesFocusBackOnEscape() = viewer(640f) { open, closes ->
        onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Aurora, by Halcyon Drift")).assertExists()
        onNodeWithText("Close").assertIsFocused()
        onNodeWithText("Close").performKeyInput { pressKey(Key.Escape) }
        mainClock.advanceTimeBy(500)
        assertEquals(false, open())
        assertEquals(1, closes())
        onNodeWithText("Show the cover").assertIsFocused()
    }

    @Test
    fun showsThePictureAtItsOwnSizeUpTo640() {
        viewer(640f) { _, _ -> onNodeWithContentDescription("Aurora, by Halcyon Drift").assertWidthIsEqualTo(640.dp) }
        viewer(200f) { _, _ -> onNodeWithContentDescription("Aurora, by Halcyon Drift").assertWidthIsEqualTo(200.dp) }
        viewer(2000f) { _, _ -> onNodeWithContentDescription("Aurora, by Halcyon Drift").assertWidthIsEqualTo(640.dp) }
    }

    @Test
    fun aPressOnThePictureOrBesideItCloses() {
        viewer(200f) { open, _ ->
            onNodeWithContentDescription("Aurora, by Halcyon Drift").performClick()
            mainClock.advanceTimeBy(500)
            assertEquals(false, open())
        }
        viewer(200f) { open, _ ->
            onRoot().performTouchInput { click(Offset(5f, height - 5f)) }
            mainClock.advanceTimeBy(500)
            assertEquals(false, open())
        }
    }

    @Test
    fun fallsBackToFallbackSrcThenToItsSquare() {
        val dir = java.nio.file.Files.createTempDirectory("covers").toFile().apply { deleteOnExit() }
        val small = java.io.File(dir, "small.png").apply {
            val image = java.awt.image.BufferedImage(300, 300, java.awt.image.BufferedImage.TYPE_INT_ARGB)
            javax.imageio.ImageIO.write(image, "png", this)
        }
        val missing = java.io.File(dir, "missing.png").toURI().toString()
        for ((fallback, width) in listOf(small.toURI().toString() to 300.dp, null to 320.dp)) runComposeUiTest {
            setContent { ZenTheme { ImageViewer(true, {}, missing, "Aurora, by Halcyon Drift", fallbackSrc = fallback) } }
            waitUntil(timeoutMillis = 5_000) {
                runCatching { onNodeWithContentDescription("Aurora, by Halcyon Drift").assertWidthIsEqualTo(width) }.isSuccess
            }
        }
    }
}
