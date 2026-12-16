package dev.rinzai.zen

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.security.MessageDigest

/**
 * Pictures fetched over the network, kept on disk so a list scrolled back, or the app opened
 * again, doesn't fetch them again: up to `max` bytes, the least recently used going first.
 */
internal class ImageDiskCache(private val dir: File, private val max: Long = 128L shl 20) {
    suspend fun fetch(url: String): ByteArray {
        if (!url.startsWith("http://") && !url.startsWith("https://")) return fetchBytes(url)
        val file = File(dir, key(url))
        withContext(Dispatchers.IO) { runCatching { file.readBytes().also { file.setLastModified(System.currentTimeMillis()) } }.getOrNull() }
            ?.let { return it }
        val bytes = fetchBytes(url)
        withContext(Dispatchers.IO) {
            // Written aside and moved in, so a half-written file is never read.
            runCatching {
                dir.mkdirs()
                val part = File.createTempFile("part", null, dir)
                part.writeBytes(bytes)
                if (!part.renameTo(file)) part.delete()
                trim()
            }
        }
        return bytes
    }

    private fun trim() {
        val files = dir.listFiles { f -> !f.name.endsWith(".tmp") }?.sortedByDescending { it.lastModified() } ?: return
        var total = 0L
        for (f in files) {
            total += f.length()
            if (total > max) f.delete()
        }
    }

    private fun key(url: String) =
        MessageDigest.getInstance("SHA-256").digest(url.toByteArray()).joinToString("") { "%02x".format(it) }
}
