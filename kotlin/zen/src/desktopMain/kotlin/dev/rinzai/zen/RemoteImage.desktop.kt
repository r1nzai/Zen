package dev.rinzai.zen

import java.io.File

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

internal actual suspend fun fetchImageBytes(url: String): ByteArray = disk.fetch(url)
