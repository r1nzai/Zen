package dev.rinzai.zen.showcase.examples.filedrop

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.PickedFile
import dev.rinzai.zen.Text
import dev.rinzai.zen.TextStyles
import dev.rinzai.zen.accepts
import dev.rinzai.zen.Zen
import dev.rinzai.zen.filedrop.FileDrop

private const val ACCEPT = ".csv,.xlsx"

/** A bank statement to import: CSV or Excel, one at a time. What it won't take, it says why. */
@Composable
fun Default() {
    var file by remember { mutableStateOf<PickedFile?>(null) }
    var refused by remember { mutableStateOf<String?>(null) }
    FileDrop(
        {
            file = it.first()
            refused = null
        },
        Modifier.widthIn(max = 448.dp).fillMaxWidth(),
        accept = ACCEPT,
        onReject = { files -> refused = if (files.all { accepts(it, ACCEPT) }) "One at a time: took the first" else "Only CSV or Excel files" },
    ) {
        Text(file?.name ?: "Drop a statement here", color = Zen.tokens.foreground.color(), style = TextStyles.medium)
        Text(refused ?: file?.let { "${(it.size + 1023) / 1024} KB · choose another" } ?: "CSV or Excel, or click to choose", style = TextStyles.xs)
    }
}
