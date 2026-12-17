package dev.rinzai.zen.showcase.examples.imageviewer

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Text
import dev.rinzai.zen.TextStyles
import dev.rinzai.zen.Zen
import dev.rinzai.zen.box
import dev.rinzai.zen.control
import dev.rinzai.zen.focusRing
import dev.rinzai.zen.imageviewer.ImageViewer
import dev.rinzai.zen.radii
import dev.rinzai.zen.rememberControlState
import kotlin.math.max

/** The cover, drawn: 640 square, violet into pink with a light at the top left. */
private object Art : Painter() {
    override val intrinsicSize = Size(640f, 640f)
    override fun DrawScope.onDraw() {
        drawRect(Brush.linearGradient(listOf(Color(0xFFA855F7), Color(0xFFF472B6)), Offset.Zero, Offset(size.width, size.height)))
        drawRect(Brush.radialGradient(listOf(Color.White.copy(alpha = 0.35f), Color.White.copy(alpha = 0f)), Offset(size.width * 0.3f, size.height * 0.25f), max(size.width, size.height) * 0.6f))
    }
}

/** Click the cover to see it large; anywhere, Close or Escape puts it back. */
@Composable
fun Cover() {
    val t = Zen.tokens
    var open by remember { mutableStateOf(false) }
    val trigger = rememberControlState()
    Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(20.dp)) {
        Image(
            Art,
            null,
            Modifier.size(160.dp).box(Zen.radii.xl, shadows = focusRing(trigger.focusVisible)).clip(Zen.radii.xl).control(trigger, label = "Show the cover") { open = true },
        )
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text("Album", style = TextStyles.xs, color = t.mutedForeground.color())
            Text("Aurora", style = TextStyles.xl3.merge(TextStyles.semibold).merge(TextStyles.tight))
            Text("Halcyon Drift · 2026", style = TextStyles.sm, color = t.mutedForeground.color())
        }
    }
    ImageViewer(open, { open = it }, Art, "Aurora, by Halcyon Drift")
}
