package dev.rinzai.zen

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Constraints
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import androidx.compose.runtime.produceState
import kotlin.concurrent.Volatile
import androidx.compose.ui.graphics.ImageBitmap

/** An image at a URL, as <img src> loads one: null while it loads, and Broken if it can't be had. */
internal sealed interface Loaded {
    class Image(val bitmap: ImageBitmap) : Loaded
    data object Broken : Loaded
}

// The last 64 pictures loaded or shown, so a list scrolled back, or the same face twice, doesn't
// load again. Read from composition and written from any thread: each change makes a new map, so a
// reader never sees one half made, and racing writers can at worst drop a picture, loaded again.
private object Cache {
    @Volatile private var images = mapOf<String, ImageBitmap>()
    operator fun get(key: String): ImageBitmap? = images[key]?.also { set(key, it) }
    operator fun set(key: String, image: ImageBitmap) {
        val next = LinkedHashMap(images)
        next.remove(key)
        next[key] = image
        if (next.size > 64) next.remove(next.keys.first())
        images = next
    }
}

/**
 * The picture at `url`, decoded to cover `width` × `height` px (0: either way), never above its own
 * size: a cover drawn small takes that little memory.
 */
@Composable
internal fun rememberRemoteImage(url: String?, width: Int = 0, height: Int = 0): Loaded? {
    if (url == null) return null
    Cache[key(url, width, height)]?.let { return Loaded.Image(it) }
    return produceState<Loaded?>(null, url, width, height) {
        value = runCatching { load(url, width, height) }.fold({ Loaded.Image(it) }, { Loaded.Broken })
    }.value
}

/**
 * The picture at a URL (http, https, file) as a bitmap, for what draws outside composition (a
 * notification's cover): decoded to cover `width` × `height` px (0: its own size), never above its
 * own size, from the same caches as RemoteImage. Null if it can't be had.
 */
suspend fun loadRemoteImage(url: String, width: Int = 0, height: Int = width): ImageBitmap? =
    runCatching { load(url, width, height) }.getOrNull()

private fun key(url: String, width: Int, height: Int) = "$url ${width}x$height"

private suspend fun load(url: String, width: Int, height: Int): ImageBitmap {
    val key = key(url, width, height)
    Cache[key]?.let { return it }
    return withContext(Dispatchers.Default) { decodeCovering(fetchImageBytes(url), width, height) }.also { Cache[key] = it }
}

/** A URL's bytes, from the platform's disk cache where it keeps one. */
internal expect suspend fun fetchImageBytes(url: String): ByteArray

/** Decodes a picture to cover `width` × `height` px (0: either way), no bigger than it is. */
internal expect fun decodeCovering(bytes: ByteArray, width: Int, height: Int): ImageBitmap

/** How much to shrink an `iw` × `ih` picture to still cover `width` × `height` (0: either way); at most 1. */
internal fun coveringScale(iw: Int, ih: Int, width: Int, height: Int): Float {
    val sx = if (width > 0) width.toFloat() / iw else 0f
    val sy = if (height > 0) height.toFloat() / ih else 0f
    val s = maxOf(sx, sy)
    return if (s <= 0f) 1f else minOf(1f, s)
}

/** The bytes at a URL (http, https, file), off the main thread. Throws if they can't be had. */
internal expect suspend fun fetchBytes(url: String): ByteArray

/**
 * A picture at a URL (http, https, file), as `<img src>` shows one: `placeholder` while it loads,
 * `fallback` if it can't be had. Sized by `modifier`, or by the picture when that leaves it free.
 * It's decoded at the size it's drawn, and kept, on disk too (on the web, the browser's cache does
 * that), so a list scrolled back, or the app opened again, doesn't fetch it again.
 */
@Composable
fun RemoteImage(
    src: String,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    contentScale: ContentScale = ContentScale.Fit,
    alignment: Alignment = Alignment.Center,
    filterQuality: FilterQuality = DrawScope.DefaultFilterQuality,
    placeholder: @Composable () -> Unit = {},
    fallback: @Composable () -> Unit = placeholder,
) {
    BoxWithConstraints(modifier, contentAlignment = alignment, propagateMinConstraints = true) {
        // Decoded for the room it's given, in steps, so a size that animates doesn't decode it again and again.
        fun step(px: Int) = if (px == Constraints.Infinity) 0 else (px + 63) / 64 * 64
        when (val loaded = rememberRemoteImage(src, step(constraints.maxWidth), step(constraints.maxHeight))) {
            is Loaded.Image -> Image(
                loaded.bitmap,
                contentDescription,
                contentScale = contentScale,
                alignment = alignment,
                filterQuality = filterQuality,
            )
            Loaded.Broken -> fallback()
            null -> placeholder()
        }
    }
}
