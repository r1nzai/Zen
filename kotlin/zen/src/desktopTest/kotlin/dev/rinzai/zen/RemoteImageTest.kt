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
import kotlinx.coroutines.runBlocking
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
