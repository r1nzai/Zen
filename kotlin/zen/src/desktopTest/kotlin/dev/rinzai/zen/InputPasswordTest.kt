package dev.rinzai.zen

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.input.Input
import dev.rinzai.zen.input.InputType
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class InputPasswordTest {
    @Test
    fun aPasswordIsMaskedAndSaysWhatItHoldsForAutofill() = runComposeUiTest {
        mainClock.autoAdvance = false
        var typed = ""
        setContent {
            ZenTheme {
                var p by remember { mutableStateOf("") }
                Input(p, { p = it; typed = it }, label = "Password", type = InputType.Password, autoComplete = ContentType.Password)
            }
        }
        mainClock.advanceTimeBy(300)
        val field = onNode(hasSetTextAction())
        field.requestFocus()
        field.performTextInput("hunter2")
        mainClock.advanceTimeBy(300)
        assertEquals("hunter2", typed)
        val config = field.fetchSemanticsNode().config
        assertNotNull(config.getOrNull(SemanticsProperties.Password))
        assertEquals(ContentType.Password, config.getOrNull(SemanticsProperties.ContentType))
        val shown = config.getOrNull(SemanticsProperties.EditableText)?.text.orEmpty()
        assertTrue("hunter2" !in shown, "the field shows \"$shown\"")
    }
}
