package dev.rinzai.zen

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.ui.ImageComposeScene
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.progressring.ProgressRing
import kotlin.test.Test
import kotlin.test.assertTrue

/** A ring's glow follows the ring, whatever its size: it neither fills nor stops at its square. */
class ProgressRingGlowTest {
    @Test
    fun aSmallRingsGlowIsRound() = glowIsRound(size = 20, stroke = 3)

    @Test
    fun theDefaultRingsGlowIsRound() = glowIsRound(size = 84, stroke = 7)

    private fun glowIsRound(size: Int, stroke: Int) {
        val at = 40
        val scene = ImageComposeScene(at * 2 + size, at * 2 + size, Density(1f)) {
            ZenTheme {
                Box(Modifier.size((at * 2 + size).dp).background(Color.Black)) {
                    ProgressRing(1f, "Goal", Modifier.offset(at.dp, at.dp), size.dp, stroke.dp)
                }
            }
        }
        val bmp = org.jetbrains.skia.Bitmap.makeFromImage(scene.render())
        fun blue(x: Int, y: Int) = bmp.getColor(x, y) and 0xFF
        val corner = blue(at, at)
        val above = blue(at + size / 2, at - 1)
        assertTrue(corner <= 4, "the corner of its square is lit: $corner")
        assertTrue(above >= 20, "the glow stops at its square: $above")
        scene.close()
    }
}
