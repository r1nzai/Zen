package dev.rinzai.zen

import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.graphicsLayer

// Android's canvas can't read back what's under it: glass frosts the captured page instead.
internal actual fun DrawScope.blurBehind(sigma: Float, color: ColorFilter?): Boolean = false

internal actual fun Modifier.fade(alpha: () -> Float): Modifier = graphicsLayer { this.alpha = alpha() }
