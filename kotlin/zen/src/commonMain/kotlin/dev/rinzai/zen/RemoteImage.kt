package dev.rinzai.zen

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.ContentScale
import androidx.compose.runtime.produceState
import androidx.compose.ui.graphics.ImageBitmap
import org.jetbrains.compose.resources.decodeToImageBitmap

/** An image at a URL, as <img src> loads one: null while it loads, and Broken if it can't be had. */
internal sealed interface Loaded {
    class Image(val bitmap: ImageBitmap) : Loaded
    data object Broken : Loaded
}

// The last 64 images loaded, so a list scrolled back, or the same face twice, doesn't fetch again.
private object Cache {
    private val images = LinkedHashMap<String, ImageBitmap>()
    operator fun get(url: String): ImageBitmap? = images.remove(url)?.also { images[url] = it }
    operator fun set(url: String, image: ImageBitmap) {
        images.remove(url)
        images[url] = image
        if (images.size > 64) images.remove(images.keys.first())
    }
}

@Composable
internal fun rememberRemoteImage(url: String?): Loaded? {
    if (url == null) return null
    Cache[url]?.let { return Loaded.Image(it) }
    return produceState<Loaded?>(null, url) {
        value = runCatching { fetchBytes(url).decodeToImageBitmap() }
            .onSuccess { Cache[url] = it }
            .fold({ Loaded.Image(it) }, { Loaded.Broken })
    }.value
}

/** The bytes at a URL (http, https, file), off the main thread. Throws if they can't be had. */
internal expect suspend fun fetchBytes(url: String): ByteArray

/**
 * A picture at a URL (http, https, file), as `<img src>` shows one: `placeholder` while it loads,
 * `fallback` if it can't be had. Sized by `modifier`, or by the picture when that leaves it free.
 * Recent pictures are kept, so a list scrolled back doesn't fetch them again.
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
    Box(modifier, contentAlignment = alignment, propagateMinConstraints = true) {
        when (val loaded = rememberRemoteImage(src)) {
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
