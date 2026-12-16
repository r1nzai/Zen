package dev.rinzai.zen

import androidx.compose.runtime.Composable
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.net.URI

internal actual suspend fun fetchBytes(url: String): ByteArray =
    withContext(Dispatchers.IO) { URI(url).toURL().openStream().use { it.readBytes() } }

// The user's cache folder, as the OS has it.
private val disk by lazy {
    val home = System.getProperty("user.home")
    val os = System.getProperty("os.name").lowercase()
    val root = when {
        os.startsWith("windows") -> System.getenv("LOCALAPPDATA")?.let(::File) ?: File(home, "AppData/Local")
        os.startsWith("mac") -> File(home, "Library/Caches")
        else -> System.getenv("XDG_CACHE_HOME")?.let(::File) ?: File(home, ".cache")
    }
    ImageDiskCache(File(root, "zen/images"))
}

@Composable
internal actual fun rememberImageFetcher(): suspend (String) -> ByteArray = disk::fetch
