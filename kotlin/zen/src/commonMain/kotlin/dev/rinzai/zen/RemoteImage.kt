package dev.rinzai.zen

import androidx.compose.runtime.Composable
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
