package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.confirmdialog.ConfirmDialog
import kotlinx.coroutines.CompletableDeferred
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class ConfirmDialogTest {
    @Test
    fun waitsForTheConfirmThenClosesOrStaysOpenToTryAgainIfItFails() = runComposeUiTest {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        var open by mutableStateOf(true)
        var closes = 0
        var request = CompletableDeferred<Unit>()
        var calls = 0
        setContent {
            ZenTheme {
                ConfirmDialog(open, { open = it; closes++ }, "Delete?", "Delete", {
                    calls++
                    request.await()
                })
            }
        }
        mainClock.advanceTimeBy(500)
        onNodeWithText("Delete").performClick()
        mainClock.advanceTimeBy(100)
        onNodeWithText("Delete").assertIsNotEnabled()
        onNodeWithText("Cancel").assertIsNotEnabled()
        onNodeWithContentDescription("Close").performClick()
        onNodeWithText("Delete").performKeyInput { pressKey(Key.Escape) }
        mainClock.advanceTimeBy(100)
        assertEquals(0, closes)

        request.completeExceptionally(IllegalStateException("offline"))
        mainClock.advanceTimeBy(100)
        assertEquals(0, closes)
        onNodeWithText("Cancel").assertIsEnabled()
        onNodeWithText("Delete").assertIsEnabled().assertIsFocused()

        request = CompletableDeferred()
        onNodeWithText("Delete").performClick()
        request.complete(Unit)
        mainClock.advanceTimeBy(100)
        assertEquals(2, calls)
        assertEquals(1, closes)
        assertEquals(false, open)
    }
}
