package dev.rinzai.zen

import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap
import org.jetbrains.skia.FilterMipmap
import org.jetbrains.skia.FilterMode
import org.jetbrains.skia.Image
import org.jetbrains.skia.MipmapMode
import org.jetbrains.skia.Rect
import org.jetbrains.skia.Surface
import kotlin.math.ceil

// Shrunk through mipmaps, so a big picture made small doesn't shimmer.
internal actual fun decodeCovering(bytes: ByteArray, width: Int, height: Int): ImageBitmap {
    val image = Image.makeFromEncoded(bytes)
    val scale = coveringScale(image.width, image.height, width, height)
    if (scale >= 1f) return image.toComposeImageBitmap()
    val w = ceil(image.width * scale).toInt().coerceAtLeast(1)
    val h = ceil(image.height * scale).toInt().coerceAtLeast(1)
    val surface = Surface.makeRasterN32Premul(w, h)
    surface.canvas.drawImageRect(
        image,
        Rect.makeWH(image.width.toFloat(), image.height.toFloat()),
        Rect.makeWH(w.toFloat(), h.toFloat()),
        FilterMipmap(FilterMode.LINEAR, MipmapMode.LINEAR),
        null,
        true,
    )
    return surface.makeImageSnapshot().toComposeImageBitmap()
}
