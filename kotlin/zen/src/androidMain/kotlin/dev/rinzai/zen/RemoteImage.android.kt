package dev.rinzai.zen

import android.graphics.BitmapFactory
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import java.io.File

private val disk by lazy { ImageDiskCache(File(ZenInit.context.cacheDir, "zen-images")) }

internal actual suspend fun fetchImageBytes(url: String): ByteArray = disk.fetch(url)

// Decoded a power of two smaller while that still covers, as the decoder does it cheaply; the
// drawing's filtering does the rest.
internal actual fun decodeCovering(bytes: ByteArray, width: Int, height: Int): ImageBitmap {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) error("Not a picture")
    val scale = coveringScale(bounds.outWidth, bounds.outHeight, width, height)
    var sample = 1
    while (scale * sample * 2 <= 1f) sample *= 2
    val bitmap = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, BitmapFactory.Options().apply { inSampleSize = sample })
        ?: error("Not a picture")
    return bitmap.asImageBitmap()
}
