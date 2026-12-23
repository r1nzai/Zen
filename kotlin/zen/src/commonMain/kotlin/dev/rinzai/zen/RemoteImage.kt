package dev.rinzai.zen

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.node.LayoutModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.unit.IntSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Constraints
import kotlinx.coroutines.CancellationException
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
        value = loadOrNull(url, width, height)?.let { Loaded.Image(it) } ?: Loaded.Broken
    }.value
}

/**
 * The picture at a URL (http, https, file) as a bitmap, for what draws outside composition (a
 * notification's cover): decoded to cover `width` × `height` px (0: its own size), never above its
 * own size, from the same caches as RemoteImage. Null if it can't be had.
 */
suspend fun loadRemoteImage(url: String, width: Int = 0, height: Int = width): ImageBitmap? =
    loadOrNull(url, width, height)

// Called off, it ends there: it isn't a picture that can't be had.
private suspend fun loadOrNull(url: String, width: Int, height: Int): ImageBitmap? =
    runCatching { load(url, width, height) }.onFailure { if (it is CancellationException) throw it }.getOrNull()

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
    // The room it's given, learnt as it's laid out (null until then): what it's decoded for.
    var room by remember { mutableStateOf<IntSize?>(null) }
    Box(modifier.then(RoomElement { room = it }), contentAlignment = alignment, propagateMinConstraints = true) {
        val loaded = room?.let { rememberRemoteImage(src, it.width, it.height) }
        when {
            loaded is Loaded.Image -> Image(
                loaded.bitmap,
                contentDescription,
                contentScale = contentScale,
                alignment = alignment,
                filterQuality = filterQuality,
            )
            loaded == Loaded.Broken -> fallback()
            else -> placeholder()
        }
    }
}

/**
 * Tells the room a layout is given, in 64 px steps (0 where it's free), so a size that animates
 * doesn't decode the picture again and again. Only real measuring tells it: asked for its
 * intrinsic size (as Tabs or IntrinsicSize asks), it answers with its content's.
 */
private data class RoomElement(val onRoom: (IntSize) -> Unit) : ModifierNodeElement<RoomNode>() {
    override fun create() = RoomNode(onRoom)
    override fun update(node: RoomNode) {
        node.onRoom = onRoom
    }
}

private class RoomNode(var onRoom: (IntSize) -> Unit) : Modifier.Node(), LayoutModifierNode {
    private var told: IntSize? = null

    override fun MeasureScope.measure(measurable: Measurable, constraints: Constraints): MeasureResult {
        fun step(px: Int) = if (px == Constraints.Infinity) 0 else (px + 63) / 64 * 64
        val room = IntSize(step(constraints.maxWidth), step(constraints.maxHeight))
        if (room != told) {
            told = room
            onRoom(room)
        }
        val p = measurable.measure(constraints)
        return layout(p.width, p.height) { p.place(0, 0) }
    }

    override fun IntrinsicMeasureScope.minIntrinsicWidth(measurable: IntrinsicMeasurable, height: Int) = measurable.minIntrinsicWidth(height)
    override fun IntrinsicMeasureScope.maxIntrinsicWidth(measurable: IntrinsicMeasurable, height: Int) = measurable.maxIntrinsicWidth(height)
    override fun IntrinsicMeasureScope.minIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = measurable.minIntrinsicHeight(width)
    override fun IntrinsicMeasureScope.maxIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = measurable.maxIntrinsicHeight(width)
}
