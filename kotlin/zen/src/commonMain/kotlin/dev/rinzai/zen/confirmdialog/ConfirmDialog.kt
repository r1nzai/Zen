package dev.rinzai.zen.confirmdialog

import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.LocalMessages
import dev.rinzai.zen.Text
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.button.ButtonTone
import dev.rinzai.zen.button.ButtonVariant
import dev.rinzai.zen.dialog.Dialog
import dev.rinzai.zen.dialog.DialogClose
import dev.rinzai.zen.dialog.DialogFooter
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * Confirmation for destructive or irreversible actions. Cancel has focus, so Enter is the safe
 * choice. `tone = Negative` for a destructive action: the confirm button is red. `onConfirm` is
 * waited for: the confirm button spins and the dialog stays until it returns, then closes, or
 * stays open for another try if it throws (say why yourself, e.g. a toast). Meanwhile Cancel,
 * Escape and the close button wait.
 */
@Composable
fun ConfirmDialog(
    open: Boolean,
    onOpenChange: (Boolean) -> Unit,
    title: String,
    confirmLabel: String,
    onConfirm: suspend () -> Unit,
    modifier: Modifier = Modifier,
    description: String? = null,
    cancelLabel: String? = null,
    tone: ButtonTone = ButtonTone.Default,
) {
    val cancel = remember { FocusRequester() }
    val confirmButton = remember { FocusRequester() }
    val scope = rememberCoroutineScope()
    val close by rememberUpdatedState(onOpenChange)
    val action by rememberUpdatedState(onConfirm)
    var busy by remember { mutableStateOf(false) }
    var failures by remember { mutableIntStateOf(0) }
    // Busy, it was disabled, which took focus from it: give it back for another try.
    LaunchedEffect(failures) { if (failures > 0) confirmButton.requestFocus() }
    val confirm: () -> Unit = {
        busy = true
        scope.launch {
            val done = try {
                action()
                true
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                false
            }
            busy = false
            if (done) close(false) else failures++
        }
    }
    Dialog(open, { if (!busy) onOpenChange(it) }, title, modifier.width(416.dp), description, initialFocus = cancel) {
        DialogFooter {
            DialogClose(variant = ButtonVariant.Outline, enabled = !busy, focus = cancel) { Text(cancelLabel ?: LocalMessages.current.cancel) }
            Button(confirm, Modifier.focusRequester(confirmButton), tone = tone, loading = busy) { Text(confirmLabel) }
        }
    }
}
