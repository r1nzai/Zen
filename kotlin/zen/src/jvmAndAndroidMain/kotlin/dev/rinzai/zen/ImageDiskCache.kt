package dev.rinzai.zen

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.io.File
import java.net.URI
import java.security.MessageDigest

// As many at once as a browser asks of a host. A row that scrolls away while it waits never downloads.
private val downloads = Semaphore(6)

private const val TIMEOUT = 30_000

internal actual suspend fun fetchBytes(url: String): ByteArray = withContext(Dispatchers.IO) {
    val connection = URI(url).toURL().openConnection().apply {
        connectTimeout = TIMEOUT
        readTimeout = TIMEOUT
    }
    connection.getInputStream().use { input ->
        val out = ByteArrayOutputStream()
        val buffer = ByteArray(8192)
        while (true) {
            ensureActive()
            val n = input.read(buffer)
            if (n < 0) break
            out.write(buffer, 0, n)
        }
        out.toByteArray()
    }
}

/**
 * Pictures fetched over the network, kept on disk so a list scrolled back, or the app opened
 * again, doesn't fetch them again: up to `max` bytes, the least recently used going first.
 */
internal class ImageDiskCache(private val dir: File, private val max: Long = 128L shl 20) {
    private val writing = Mutex()

    // Bytes in `dir`, kept up as pictures are added: counted at the first, and again by each trim.
    private var size = -1L

    suspend fun fetch(url: String): ByteArray {
        if (!url.startsWith("http://") && !url.startsWith("https://")) return fetchBytes(url)
        val file = File(dir, key(url))
        withContext(Dispatchers.IO) { runCatching { file.readBytes().also { file.setLastModified(System.currentTimeMillis()) } }.getOrNull() }
            ?.let { return it }
        val bytes = downloads.withPermit { fetchBytes(url) }
        withContext(NonCancellable + Dispatchers.IO) { runCatching { write(file, bytes) } }
        return bytes
    }

    private suspend fun write(file: File, bytes: ByteArray) {
        dir.mkdirs()
        // Written aside and moved in, so a half-written file is never read.
        val part = File.createTempFile("part", null, dir)
        try {
            part.writeBytes(bytes)
            writing.withLock {
                if (size < 0) size = saved().sumOf { it.length() }
                val replaced = file.length()
                if (part.renameTo(file)) size += bytes.size - replaced
                if (size > max) trim()
            }
        } finally {
            part.delete()
        }
    }

    // Down to a tenth under `max`, so the next picture doesn't need it again.
    private fun trim() {
        class Saved(val file: File, val used: Long, val length: Long)
        // Read once each: a sort that asks the disk would ask at every comparison.
        val files = saved().map { Saved(it, it.lastModified(), it.length()) }.sortedBy { it.used }
        size = files.sumOf { it.length }
        for (f in files) {
            if (size <= max / 10 * 9) break
            if (f.file.delete()) size -= f.length
        }
    }

    private fun saved(): List<File> = dir.listFiles { f -> !f.name.endsWith(".tmp") }.orEmpty().asList()

    private fun key(url: String) =
        MessageDigest.getInstance("SHA-256").digest(url.toByteArray()).joinToString("") { "%02x".format(it) }
}
