package dev.rinzai.zen

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.unit.dp
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.toast.LocalToaster
import dev.rinzai.zen.toast.ToastProvider
import dev.rinzai.zen.toast.ToastTone
import dev.rinzai.zen.toast.Toaster
import kotlin.test.Test
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class ToastTest {
    @Test
    fun theIdItGivesUpdatesTheToastStartingItsCountdownAfreshAndDismissesIt() = runComposeUiTest {
        // The theme's light never rests, so the clock is moved by hand.
        mainClock.autoAdvance = false
        lateinit var toast: Toaster
        setContent { ZenTheme { ToastProvider { toast = LocalToaster.current } } }
        mainClock.advanceTimeBy(100)
        val id = toast("Uploading…", timeout = 0)
        mainClock.advanceTimeBy(5000)
        toast.update(id, "Uploaded", tone = ToastTone.Positive, timeout = 1000)
        mainClock.advanceTimeBy(900)
        onNodeWithText("Uploading…").assertDoesNotExist()
        onNodeWithText("Uploaded").assertExists()
        mainClock.advanceTimeBy(100 + 400)
        onNodeWithText("Uploaded").assertDoesNotExist()

        val next = toast("Uploading…", timeout = 0)
        mainClock.advanceTimeBy(100)
        toast.dismiss(next)
        mainClock.advanceTimeBy(400)
        onNodeWithText("Uploading…").assertDoesNotExist()
        // One already gone is left be.
        toast.update(next, "Uploaded")
        mainClock.advanceTimeBy(100)
        onNodeWithText("Uploaded").assertDoesNotExist()
    }

    @Test
    fun theFirstToastShowsWhole() = runComposeUiTest {
        mainClock.autoAdvance = false
        lateinit var toast: Toaster
        setContent { ZenTheme { ToastProvider { toast = LocalToaster.current } } }
        mainClock.advanceTimeBy(100)
        toast("Uploading statement…", description = "march-2026.pdf", timeout = 0)
        mainClock.advanceTimeBy(1000)
        val card = onNodeWithContentDescription("Uploading statement…. march-2026.pdf").getBoundsInRoot()
        assertTrue(card.bottom - card.top > 60.dp, "the toast is ${card.bottom - card.top} tall")
    }
}
