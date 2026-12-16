package dev.rinzai.zen

import androidx.compose.foundation.layout.Column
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
import kotlin.test.Test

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
}
