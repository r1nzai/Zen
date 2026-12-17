package dev.rinzai.zen

import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.ColorMatrix
import androidx.compose.ui.graphics.asSkiaColorFilter
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import org.jetbrains.skia.Canvas
import org.jetbrains.skia.FilterTileMode
import org.jetbrains.skia.IRect
import org.jetbrains.skia.ImageFilter
import org.jetbrains.skia.Paint
import org.jetbrains.skia.Rect
import kotlin.math.ceil

// Skia reads what's already drawn under the box as the frame is drawn, as Chrome's backdrop-filter
// does: nothing behind is drawn again, and glass needn't redraw as the page under it scrolls.
internal actual fun DrawScope.blurBehind(sigma: Float, saturation: Float): Boolean {
    val w = ceil(size.width).toInt()
    val h = ceil(size.height).toInt()
    // Mirrored at the box's own edges, not blurring in what's beside it, as Chrome does.
    val blur = if (sigma > 0f) ImageFilter.makeBlur(sigma * density, sigma * density, FilterTileMode.MIRROR, null, IRect.makeWH(w, h)) else null
    val filter = if (saturation == 1f) blur else
        ImageFilter.makeColorFilter(ColorFilter.colorMatrix(ColorMatrix().apply { setToSaturation(saturation) }).asSkiaColorFilter(), blur, null)
    if (filter == null) return true
    drawIntoCanvas {
        val canvas = it.nativeCanvas
        canvas.saveLayer(Canvas.SaveLayerRec(Rect.makeWH(w.toFloat(), h.toFloat()), null, filter))
        canvas.restore()
    }
    return true
}

// A layer that starts empty would leave the glass inside it nothing to frost: this one starts as a
// copy of what's under it, which composited back at `alpha` comes out exactly as opacity does.
internal actual fun Modifier.fade(alpha: () -> Float): Modifier = drawWithContent {
    val a = alpha()
    if (a >= 1f) drawContent()
    else if (a > 0f) drawIntoCanvas {
        val canvas = it.nativeCanvas
        canvas.saveLayer(Canvas.SaveLayerRec(null, Paint().apply { setAlphaf(a) }, null, null, Canvas.SaveLayerFlags(Canvas.SaveLayerFlagsSet.InitWithPrevious)))
        drawContent()
        canvas.restore()
    }
}
