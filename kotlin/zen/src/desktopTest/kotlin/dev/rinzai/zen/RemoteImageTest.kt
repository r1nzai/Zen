package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.jetbrains.skia.Bitmap
import org.jetbrains.skia.EncodedImageFormat
import org.jetbrains.skia.Image
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import java.net.InetSocketAddress
import java.util.concurrent.atomic.AtomicInteger
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class RemoteImageTest {
    @Test
    fun showsThePictureOrItsFallback() = runComposeUiTest {
        val png = File.createTempFile("cover", ".png").apply {
            deleteOnExit()
            val bmp = Bitmap().apply { allocN32Pixels(8, 4) }
            writeBytes(Image.makeFromBitmap(bmp).encodeToData(EncodedImageFormat.PNG)!!.bytes)
        }
        setContent {
            ZenTheme {
                Column {
                    RemoteImage(png.toURI().toString(), "Cover", Modifier.size(48.dp), contentScale = ContentScale.Crop, filterQuality = FilterQuality.High)
                    RemoteImage(png.toURI().toString(), "Natural")
                    RemoteImage(File(png.parent, "missing-cover.png").toURI().toString(), "Gone", fallback = { Text("No cover") })
                }
            }
        }
        waitUntil(timeoutMillis = 5_000) { runCatching { onNodeWithContentDescription("Natural").assertExists() }.isSuccess && runCatching { onNodeWithText("No cover").assertExists() }.isSuccess }
        onNodeWithContentDescription("Cover").assertWidthIsEqualTo(48.dp).assertHeightIsEqualTo(48.dp)
        onNodeWithContentDescription("Natural").assertWidthIsEqualTo(8.dp).assertHeightIsEqualTo(4.dp)
    }

    private fun png(w: Int, h: Int): ByteArray {
        val bmp = Bitmap().apply { allocN32Pixels(w, h) }
        return Image.makeFromBitmap(bmp).encodeToData(EncodedImageFormat.PNG)!!.bytes
    }

    @Test
    fun decodesAtTheSizeItCovers() {
        val wide = png(400, 200)
        decodeCovering(wide, 64, 64).let { assertEquals(128 to 64, it.width to it.height) }
        decodeCovering(wide, 64, 0).let { assertEquals(64 to 32, it.width to it.height) }
        // Never above its own size.
        decodeCovering(wide, 1000, 1000).let { assertEquals(400 to 200, it.width to it.height) }
        decodeCovering(wide, 0, 0).let { assertEquals(400 to 200, it.width to it.height) }
    }

    @Test
    fun fetchesOnceAndKeepsItOnDisk() {
        val hits = AtomicInteger()
        val body = png(8, 8)
        val server = com.sun.net.httpserver.HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0).apply {
            createContext("/cover.png") { x ->
                hits.incrementAndGet()
                x.sendResponseHeaders(200, body.size.toLong())
                x.responseBody.use { it.write(body) }
            }
            start()
        }
        try {
            val dir = kotlin.io.path.createTempDirectory("zen-images").toFile().apply { deleteOnExit() }
            val url = "http://127.0.0.1:${server.address.port}/cover.png"
            runBlocking {
                ImageDiskCache(dir).fetch(url)
                ImageDiskCache(dir).fetch(url)
                assertEquals(body.toList(), ImageDiskCache(dir).fetch(url).toList())
            }
            assertEquals(1, hits.get())
        } finally {
            server.stop(0)
        }
    }

    @Test
    fun trimsTheLeastRecentlyUsedOnceOverItsLimit() {
        val server = serve { ByteArray(100) }
        val dir = kotlin.io.path.createTempDirectory("zen-images").toFile()
        try {
            // Saved by an earlier run, and counted: 9 of the 10 that fit.
            repeat(9) { File(dir, "old$it").apply { writeBytes(ByteArray(100)); setLastModified(1_000_000L + it * 10_000) } }
            val cache = ImageDiskCache(dir, max = 1000)
            runBlocking {
                cache.fetch("${server.url}/a")
                assertEquals(10, dir.list()!!.size)
                cache.fetch("${server.url}/b")
            }
            // Eleven was over: down to nine tenths, the oldest two gone.
            assertEquals(9, dir.list()!!.size)
            assertEquals(listOf(false, false, true), (0..2).map { File(dir, "old$it").exists() })
        } finally {
            server.stop()
            dir.deleteRecursively()
        }
    }

    @Test
    fun aFlingDownloadsAFewAtOnceAndOnlyWhatStays() {
        val hits = AtomicInteger()
        val now = AtomicInteger()
        val most = AtomicInteger()
        val gate = java.util.concurrent.CountDownLatch(1)
        val server = serve {
            hits.incrementAndGet()
            most.accumulateAndGet(now.incrementAndGet(), ::maxOf)
            gate.await()
            now.decrementAndGet()
            ByteArray(100)
        }
        val dir = kotlin.io.path.createTempDirectory("zen-images").toFile()
        try {
            val cache = ImageDiskCache(dir)
            runBlocking(Dispatchers.Default) {
                val passed = List(40) { launch { cache.fetch("${server.url}/passed$it") } }
                withTimeout(5_000) { while (hits.get() < 6) delay(5) }
                passed.forEach { it.cancel() }
                val stays = async { cache.fetch("${server.url}/stays") }
                gate.countDown()
                assertEquals(100, stays.await().size)
            }
            assertEquals(6, most.get())
            assertEquals(7, hits.get())
        } finally {
            gate.countDown()
            server.stop()
            dir.deleteRecursively()
        }
    }

    private class Server(val url: String, val stop: () -> Unit)

    private fun serve(body: () -> ByteArray): Server {
        val threads = java.util.concurrent.Executors.newCachedThreadPool()
        val server = com.sun.net.httpserver.HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0).apply {
            executor = threads
            createContext("/") { x ->
                val bytes = body()
                x.sendResponseHeaders(200, bytes.size.toLong())
                x.responseBody.use { it.write(bytes) }
            }
            start()
        }
        return Server("http://127.0.0.1:${server.address.port}") { server.stop(0); threads.shutdownNow() }
    }

    @Test
    fun loadsOutsideComposition() {
        val file = File.createTempFile("cover", ".png").apply { deleteOnExit(); writeBytes(png(400, 200)) }
        runBlocking {
            val cover = loadRemoteImage(file.toURI().toString(), 64)!!
            assertEquals(128 to 64, cover.width to cover.height)
            assertEquals(null, loadRemoteImage(File(file.parent, "missing-cover.png").toURI().toString()))
        }
    }

    @Test
    fun answersIntrinsicSizesInTabsAndIntrinsicRows() = runComposeUiTest {
        val file = File.createTempFile("cover", ".png").apply { deleteOnExit(); writeBytes(png(8, 4)) }
        val url = file.toURI().toString()
        setContent {
            ZenTheme {
                Column {
                    // Tabs without a fixed width asks its panels for their intrinsic width.
                    dev.rinzai.zen.tabs.Tabs("a", {}) {
                        dev.rinzai.zen.tabs.TabList { dev.rinzai.zen.tabs.Tab("a") { Text("Songs") } }
                        dev.rinzai.zen.tabs.TabPanel("a") {
                            RemoteImage(url, "In tabs", Modifier.size(40.dp), contentScale = ContentScale.Crop, fallback = { Text("x") })
                        }
                    }
                    Row(Modifier.height(androidx.compose.foundation.layout.IntrinsicSize.Min)) {
                        RemoteImage(url, "In a row")
                        Text("Title")
                    }
                }
            }
        }
        waitUntil(timeoutMillis = 5_000) { runCatching { onNodeWithContentDescription("In a row").assertExists(); onNodeWithContentDescription("In tabs").assertExists() }.isSuccess }
        onNodeWithContentDescription("In tabs").assertWidthIsEqualTo(40.dp).assertHeightIsEqualTo(40.dp)
        onNodeWithContentDescription("In a row").assertWidthIsEqualTo(8.dp)
    }
}
