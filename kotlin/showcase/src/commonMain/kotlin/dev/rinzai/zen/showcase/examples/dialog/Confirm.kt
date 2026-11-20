package dev.rinzai.zen.showcase.examples.dialog

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.rinzai.zen.Text
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.button.ButtonTone
import dev.rinzai.zen.confirmdialog.ConfirmDialog
import kotlinx.coroutines.delay

/** `onConfirm` is waited for: the dialog stays open, the button spinning, until it's done. */
@Composable
fun Confirm() {
    var open by remember { mutableStateOf(false) }
    Button({ open = true }, tone = ButtonTone.Negative) { Text("Delete goal") }
    ConfirmDialog(
        open,
        { open = it },
        title = "Delete this goal?",
        description = "Its progress history is removed too. This can't be undone.",
        confirmLabel = "Delete",
        tone = ButtonTone.Negative,
        // Stands in for a request; were it to throw, the dialog would stay open to try again.
        onConfirm = { delay(1200) },
    )
}
