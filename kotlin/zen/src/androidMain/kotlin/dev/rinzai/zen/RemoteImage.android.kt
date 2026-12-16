package dev.rinzai.zen

import android.graphics.BitmapFactory
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.net.URI

internal actual suspend fun fetchBytes(url: String): ByteArray =
    withContext(Dispatchers.IO) { URI(url).toURL().openStream().use { it.readBytes() } }

private var disk: ImageDiskCache? = null

@Composable
internal actual fun rememberImageFetcher(): suspend (String) -> ByteArray {
    val dir = LocalContext.current.cacheDir
    return remember(dir) {
        val cache = disk ?: ImageDiskCache(File(dir, "zen-images")).also { disk = it }
        cache::fetch
    }
}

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
