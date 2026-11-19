package dev.rinzai.zen

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.utf16CodePoint
import kotlin.time.TimeMark
import kotlin.time.TimeSource

/** Type to jump, as in a native list: keys typed within 700ms of each other search together. */
internal class Typeahead {
    private var text = ""
    private var at: TimeMark? = null

    /**
     * Where typing `e` moves among `labels` from `current` (-1 for none): the current one when
     * nothing matches, or null when `e` isn't typing, so it's the caller's. Space is typing only
     * while a search goes on.
     */
    fun find(e: KeyEvent, labels: List<String>, current: Int, locale: String): Int? {
        val ch = if (e.key == Key.Spacebar) ' '.code else e.utf16CodePoint
        val going = text.isNotEmpty() && at?.let { it.elapsedNow().inWholeMilliseconds < 700 } == true
        if (ch < 32 || (ch == 32 && !going) || e.isShortcut) return null
        text = (if (going) text else "") + ch.toChar()
        at = TimeSource.Monotonic.markNow()
        return find(text, labels, current, locale)
    }
}

/**
 * A letter, or the same one again, moves on to the next label starting with it; more letters may
 * stay on the current label. Case and accents don't count.
 */
private fun find(text: String, labels: List<String>, current: Int, locale: String): Int {
    val typed = fold(text, locale)
    if (typed.isEmpty() || labels.isEmpty()) return current
    val again = typed.all { it == typed[0] }
    val prefix = if (again) typed.substring(0, 1) else typed
    val start = if (again) current + 1 else maxOf(current, 0)
    for (n in labels.indices) {
        val i = (start + n) % labels.size
        if (fold(labels[i].trimStart(), locale).startsWith(prefix)) return i
    }
    return current
}
