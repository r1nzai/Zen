package dev.rinzai.zen

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.carousel.Carousel
import dev.rinzai.zen.carousel.CarouselContent
import dev.rinzai.zen.carousel.CarouselControls
import dev.rinzai.zen.carousel.CarouselItem
import dev.rinzai.zen.carousel.CarouselNext
import dev.rinzai.zen.carousel.CarouselPrevious
import kotlin.test.Test

@OptIn(ExperimentalTestApi::class)
class CarouselArrowsTest {
    @Test
    fun withNothingToScrollTheArrowsAreNotThere() = runComposeUiTest {
        var width by mutableStateOf(800.dp)
        setContent {
            ZenTheme {
                Box(Modifier.width(width)) {
                    Carousel {
                        CarouselContent { repeat(4) { CarouselItem(basis = 180.dp) { Text("Artist $it") } } }
                        CarouselControls { CarouselPrevious(); CarouselNext() }
                    }
                }
            }
        }
        waitForIdle()
        onAllNodesWithContentDescription("Next slide").assertCountEquals(0)
        onAllNodesWithContentDescription("Previous slide").assertCountEquals(0)
        width = 400.dp
        waitForIdle()
        onAllNodesWithContentDescription("Next slide").assertCountEquals(1)
    }
}
