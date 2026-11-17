package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.input.Input
import kotlin.test.Test
import kotlin.test.assertEquals

@OptIn(ExperimentalTestApi::class)
class InputSubmitTest {
    @Test
    fun enterSubmitsWhatWasTyped() = runComposeUiTest {
        mainClock.autoAdvance = false
        var submitted: String? = null
        setContent {
            ZenTheme {
                var q by remember { mutableStateOf("") }
                Input(q, { q = it }, label = "Search", onSubmit = { submitted = q })
            }
        }
        mainClock.advanceTimeBy(300)
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        field.performTextInput("aurora")
        field.performKeyInput { pressKey(Key.Enter) }
        mainClock.advanceTimeBy(300)
        assertEquals("aurora", submitted)
    }
}
