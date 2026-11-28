package dev.rinzai.zen.showcase.examples.toast

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Text
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.button.ButtonVariant
import dev.rinzai.zen.toast.LocalToaster
import dev.rinzai.zen.toast.ToastTone
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private class Upload(val id: Int, val job: Job)

/** One toast through a task: it stays while the work runs (timeout 0), then says how it went (update), or goes when it's cancelled (dismiss). */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Progress() {
    val toast = LocalToaster.current
    val scope = rememberCoroutineScope()
    val upload = remember { arrayOfNulls<Upload>(1) }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Button({
            if (upload[0] == null) {
                val id = toast("Uploading statement…", description = "march-2026.pdf", timeout = 0)
                upload[0] = Upload(id, scope.launch {
                    delay(2500)
                    toast.update(id, "Statement uploaded", description = "42 entries to review.", tone = ToastTone.Positive)
                    upload[0] = null
                })
            }
        }) { Text("Upload statement") }
        Button({
            upload[0]?.let {
                it.job.cancel()
                toast.dismiss(it.id)
                upload[0] = null
            }
        }, variant = ButtonVariant.Outline) { Text("Cancel upload") }
    }
}
