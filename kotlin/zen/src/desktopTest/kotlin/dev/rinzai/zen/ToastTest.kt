package dev.rinzai.zen

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.toast.LocalToaster
import dev.rinzai.zen.toast.ToastProvider
import dev.rinzai.zen.toast.ToastTone
import dev.rinzai.zen.toast.Toaster
import kotlin.test.Test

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
}
