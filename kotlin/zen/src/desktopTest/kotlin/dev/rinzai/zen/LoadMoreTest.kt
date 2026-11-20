package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.loadmore.LoadMore
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class LoadMoreTest {
    @Test
    fun afterALoadFailsItSaysSoAndWaitsToBePressed() = runComposeUiTest {
        mainClock.autoAdvance = false
        var calls = 0
        var loading by mutableStateOf(false)
        var failed by mutableStateOf(false)
        setContent {
            ZenTheme {
                LoadMore(
                    {
                        calls++
                        loading = true
                        failed = false
                    },
                    hasMore = true,
                    loading = loading,
                    failed = failed,
                )
            }
        }
        mainClock.advanceTimeBy(100)
        assertEquals(1, calls)
        // The request fails.
        loading = false
        failed = true
        mainClock.advanceTimeBy(100)
        assertEquals(1, calls)
        onNodeWithText("Couldn’t load more.").assertExists()
        onNodeWithText("Try again").performClick()
        mainClock.advanceTimeBy(100)
        assertEquals(2, calls)
    }
}
