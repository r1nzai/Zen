package dev.rinzai.zen.imageviewer

import androidx.compose.foundation.Image
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.painter.BitmapPainter
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.PointerType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.dialog
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Ease
import dev.rinzai.zen.Loaded
import dev.rinzai.zen.LocalMessages
import dev.rinzai.zen.LocalPage
import dev.rinzai.zen.Portal
import dev.rinzai.zen.Text
import dev.rinzai.zen.Zen
import dev.rinzai.zen.box
import dev.rinzai.zen.button.Button
import dev.rinzai.zen.button.ButtonSize
import dev.rinzai.zen.button.ButtonVariant
import dev.rinzai.zen.coarsePointer
import dev.rinzai.zen.dialog.ModalScrim
import dev.rinzai.zen.dialog.ModalToasts
import dev.rinzai.zen.dialog.rememberModal
import dev.rinzai.zen.radii
import dev.rinzai.zen.reducedMotion
import dev.rinzai.zen.rememberRemoteImage
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import dev.rinzai.zen.spinner.Spinner
import kotlin.math.min

/** The most a picture is shown at, as the web's 40rem. */
private val MAX = 640.dp

/** The square holding its place while it loads, as the web's 20rem. */
private val PLACE = 320.dp

/**
 * A picture shown large over the page, as a music app opens album art: the picture at `src` (a
 * large source, not the thumbnail that opened it; from RemoteImage's caches), centred at its own
 * size (a pixel of it to a dp, as the web's CSS pixel), at most 640dp and inside the window, over
 * the page dimmed and gone grey, with Close under it. A press anywhere, Close or Escape closes it.
 * It's a modal dialog named by `contentDescription`: focus goes in and comes back. It fades in where
 * it opens, growing up out of its bottom edge, and the page goes grey once it's there; closing, the
 * page's colour is back at once as the picture shrinks away. Under a mouse the picture leans away
 * from it, as if pressed where it points. While the picture loads a muted square holds its place, a spinner in it;
 * if it can't be had, `fallbackSrc` (a smaller copy already at hand, say) is shown instead, or the
 * square stays.
 */
@Composable
fun ImageViewer(
    open: Boolean,
    onOpenChange: (Boolean) -> Unit,
    src: String,
    contentDescription: String,
    modifier: Modifier = Modifier,
    fallbackSrc: String? = null,
) {
    val px = with(LocalDensity.current) { MAX.roundToPx() }
    // Fetched once it's opened, decoded no bigger than it can be shown.
    var wanted by remember { mutableStateOf(false) }
    if (open) wanted = true
    val first = rememberRemoteImage(src.takeIf { wanted }, px, px)
    val second = rememberRemoteImage(fallbackSrc.takeIf { first is Loaded.Broken }, px, px)
    val loaded = (first as? Loaded.Image) ?: (second as? Loaded.Image)
    val painter = loaded?.let { remember(it.bitmap) { BitmapPainter(it.bitmap) } }
    val failed = first is Loaded.Broken && (fallbackSrc == null || second is Loaded.Broken)
    Viewer(open, onOpenChange, painter, failed, contentDescription, modifier)
}

/** ImageViewer for a picture already at hand: `painter` at its intrinsic size, a pixel of it to a dp. */
@Composable
fun ImageViewer(open: Boolean, onOpenChange: (Boolean) -> Unit, painter: Painter, contentDescription: String, modifier: Modifier = Modifier) =
    Viewer(open, onOpenChange, painter, false, contentDescription, modifier)

@Composable
private fun Viewer(open: Boolean, onOpenChange: (Boolean) -> Unit, painter: Painter?, failed: Boolean, contentDescription: String, modifier: Modifier) {
    val page = LocalPage.current
    val m = LocalMessages.current
    val close by rememberUpdatedState { onOpenChange(false) }
    val state = rememberModal(open, { close() }, grow = false)
    val focus = remember { FocusRequester() }
    val focusManager = LocalFocusManager.current
    var holding by remember { mutableStateOf(true) }
    val motion = rememberViewerMotion(open)
    LaunchedEffect(open) { if (open) holding = true }
    if (!state.mounted) return
    Portal(page.top) {
        // The picture and the space around it are the scrim's: a press on either closes it.
        ModalScrim({ motion.scrim.value }, grey = { motion.grey }) { close() }
        Column(
            Modifier
                .align(Alignment.Center)
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .then(modifier)
                .graphicsLayer {
                    alpha = motion.shown.value
                    scaleX = motion.scale.value
                    scaleY = motion.scale.value
                    // Out of the picture's bottom edge, above Close.
                    transformOrigin = TransformOrigin(0.5f, if (size.height > 0f) (size.height - CLOSE_ROW.toPx()) / size.height else 1f)
                }
                .semantics {
                    dialog()
                    paneTitle = contentDescription
                }
                .focusRequester(focus)
                .onFocusChanged { if (it.hasFocus && !it.isFocused) holding = false }
                .focusable(holding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            // Focus goes to Close once it's laid out; on a touch screen it stays on the viewer.
            if (open) LaunchedEffect(Unit) {
                withFrameNanos {}
                runCatching { focus.requestFocus() }
                if (!coarsePointer) focusManager.moveFocus(FocusDirection.Next)
            }
            val window = page.viewport
            if (painter != null) {
                val own = painter.intrinsicSize.takeIf { it.isSpecified() } ?: Size(MAX.value, MAX.value)
                // As max-width: min(40rem, 100vw - 2rem) and max-height: min(40rem, 100dvh - 7rem).
                val fit = minOf(1f, min(MAX.value, window.width.value - 32f) / own.width, min(MAX.value, window.height.value - 112f) / own.height)
                Image(
                    painter,
                    contentDescription,
                    Modifier
                        .size((own.width * fit).dp, (own.height * fit).dp)
                        .lean { close() }
                        .box(Zen.radii.xl, shadows = listOf(Zen.tokens.glassShadow))
                        .clip(Zen.radii.xl),
                    contentScale = ContentScale.Fit,
                )
            } else {
                // As size: min(20rem, 100vw - 2rem, 100dvh - 7rem).
                val side = minOf(PLACE.value, window.width.value - 32f, window.height.value - 112f).dp
                Box(
                    Modifier
                        .size(side)
                        .box(Zen.radii.xl, fill = SolidColor(Zen.tokens.tint.color(0.06f)))
                        .semantics { this.contentDescription = contentDescription; role = Role.Image },
                    contentAlignment = Alignment.Center,
                ) { if (!failed) Spinner(size = 24.dp, color = Zen.tokens.mutedForeground.color()) }
            }
            Button(onClick = { close() }, variant = ButtonVariant.Ghost, size = ButtonSize.Sm) { Text(m.close) }
        }
        ModalToasts(state)
    }
}

/** How far the picture leans at its edges under the pointer, in degrees. */
private const val TILT = 6f

/**
 * Leans away from a mouse over it, as if pressed where it points: up to TILT at its edges,
 * following in 200ms, upright again once it leaves. A press on it is the scrim's: it calls `onPress`.
 */
@Composable
private fun Modifier.lean(onPress: () -> Unit): Modifier {
    val reduced = reducedMotion()
    val scope = rememberCoroutineScope()
    val x = remember { Animatable(0f) }
    val y = remember { Animatable(0f) }
    val press by rememberUpdatedState(onPress)
    fun towards(rx: Float, ry: Float) {
        scope.launch { x.animateTo(rx, tween(200, easing = Ease.OutSoft)) }
        scope.launch { y.animateTo(ry, tween(200, easing = Ease.OutSoft)) }
    }
    return this
        .graphicsLayer {
            rotationX = x.value
            rotationY = y.value
            // perspective(1000px), as the web's: Skia's camera counts in 72nds of an inch.
            cameraDistance = 1000.dp.toPx() / 72f
        }
        .pointerInput(reduced) {
            awaitPointerEventScope {
                var pressed = false
                while (true) {
                    val e = awaitPointerEvent()
                    val c = e.changes.first()
                    e.changes.forEach { it.consume() }
                    when (e.type) {
                        PointerEventType.Press -> pressed = true
                        PointerEventType.Release -> if (pressed) { pressed = false; press() }
                        PointerEventType.Exit -> towards(0f, 0f)
                        PointerEventType.Move, PointerEventType.Enter -> if (c.type != PointerType.Touch && !reduced) {
                            // From -1 to 1 across it, in its own (untilted) box: the side under the
                            // pointer goes away.
                            val nx = c.position.x / size.width * 2 - 1
                            val ny = c.position.y / size.height * 2 - 1
                            towards(-ny * TILT, nx * TILT)
                        }
                    }
                }
            }
        }
}

/** Close and the gap above it, under the picture. */
private val CLOSE_ROW = 44.dp

/**
 * As a music app opens a cover: the picture fades in growing from 3/4 size as the page dims, and
 * the page goes grey once it's in (200ms); closing, the page is back at once while the picture
 * shrinks towards 0.6 and fades (170ms).
 */
@Stable
private class ViewerMotion {
    val shown = Animatable(0f)
    val scale = Animatable(0.75f)
    val scrim = Animatable(0f)
    var grey by mutableStateOf(false)
}

@Composable
private fun rememberViewerMotion(open: Boolean): ViewerMotion {
    val reduced = reducedMotion()
    val motion = remember { ViewerMotion() }
    LaunchedEffect(open) {
        if (open) {
            if (!reduced) coroutineScope {
                motion.scale.snapTo(0.75f)
                launch { motion.shown.animateTo(1f, tween(200, easing = Ease.OutSoft)) }
                launch { motion.scale.animateTo(1f, tween(200, easing = Ease.OutSoft)) }
                launch { motion.scrim.animateTo(1f, tween(200, easing = Ease.Css)) }
            } else {
                motion.shown.snapTo(1f)
                motion.scale.snapTo(1f)
                motion.scrim.snapTo(1f)
            }
            motion.grey = true
        } else {
            motion.grey = false
            motion.scrim.snapTo(0f)
            if (!reduced) coroutineScope {
                launch { motion.shown.animateTo(0f, tween(170, easing = Ease.Linear)) }
                launch { motion.scale.animateTo(0.6f, tween(170, easing = Ease.OutSoft)) }
            } else motion.shown.snapTo(0f)
        }
    }
    return motion
}

private fun Size.isSpecified() = width.isFinite() && height.isFinite() && width > 0f && height > 0f
