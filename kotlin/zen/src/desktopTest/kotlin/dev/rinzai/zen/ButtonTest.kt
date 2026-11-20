package dev.rinzai.zen

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import dev.rinzai.zen.button.Button
import kotlin.test.Test

@OptIn(ExperimentalTestApi::class)
class ButtonTest {
    @Test
    fun aDisabledOrBusyButtonIsStillAButtonSaidToBeOff() = runComposeUiTest {
        mainClock.autoAdvance = false
        setContent {
            ZenTheme {
                Button({}, enabled = false) { Text("Save") }
                Button({}, loading = true) { Text("Delete") }
            }
        }
        mainClock.advanceTimeBy(100)
        for (name in listOf("Save", "Delete")) {
            onNodeWithText(name)
                .assertIsNotEnabled()
                .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        }
    }
}
