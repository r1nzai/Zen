package dev.rinzai.zen

import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isMetaPressed

/** Alt, Ctrl or ⌘ is held: the key is a shortcut (the system's Back and Forward, a jump by word), not a component's to take. */
internal val KeyEvent.isShortcut: Boolean get() = isAltPressed || isCtrlPressed || isMetaPressed
