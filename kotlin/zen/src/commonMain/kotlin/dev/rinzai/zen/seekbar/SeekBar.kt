package dev.rinzai.zen.seekbar

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import dev.rinzai.zen.LocalMessages
import dev.rinzai.zen.LocalTextStyle
import dev.rinzai.zen.Text
import dev.rinzai.zen.TextStyles
import dev.rinzai.zen.Zen
import dev.rinzai.zen.box
import dev.rinzai.zen.formatDuration
import dev.rinzai.zen.isShortcut
import dev.rinzai.zen.radii
import dev.rinzai.zen.slider.RailLook
import dev.rinzai.zen.slider.SliderSize
import dev.rinzai.zen.slider.drawRail
import dev.rinzai.zen.slider.pointedAt
import dev.rinzai.zen.slider.rangeInput
import dev.rinzai.zen.slider.rememberRail
import dev.rinzai.zen.transition
import kotlinx.coroutines.delay
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.time.Duration
import kotlin.time.DurationUnit
import kotlin.time.TimeSource

/** Where the time played and the length go: either side of the bar, or under its ends (a phone's Now Playing screen). */
enum class SeekTimes { Beside, Below }

// Seconds an arrow key moves, as video players do.
private const val KEY_STEP = 5.0

/**
 * Where playback is in a track, and the way to move it: filled up to the current time, shaded on
 * to what's loaded, between the time played and the length. It's a thin line until it's pointed at,
 * when its handle shows and a bubble says the time under the pointer. While dragging, the time
 * follows the handle and the track keeps playing; letting go seeks. The arrow keys seek 5 seconds.
 */
@Composable
fun SeekBar(
    currentTime: Double,
    duration: Double,
    onSeek: (Double) -> Unit,
    modifier: Modifier = Modifier,
    buffered: Double = 0.0,
    times: SeekTimes = SeekTimes.Beside,
    enabled: Boolean = true,
    label: String? = null,
    /** While the time is running (playing, not waiting for data): the bar glides on between time updates. */
    playing: Boolean = false,
    /** How fast it moves on while playing. */
    playbackRate: Double = 1.0,
    /** Whether the time under the pointer shows over the bar, or where a drag would land. */
    bubble: Boolean = true,
) {
    val t = Zen.tokens
    val m = LocalMessages.current
    var dragging by remember { mutableStateOf<Double?>(null) }
    // Once let go, the handle stays where it was dropped until the player reports the seek.
    var dropped by remember { mutableStateOf<Pair<Double, Double>?>(null) }
    val settling = dropped?.takeIf { it.second == currentTime }?.first
    val time = (dragging ?: settling ?: currentTime).coerceIn(0.0, maxOf(duration, 0.0))
    val off = !enabled || duration <= 0.0
    fun share(time: Double) = if (duration > 0) (min(time, duration) / duration).toFloat() else 0f
    // The handle's run in px, as last drawn.
    val travel = remember { floatArrayOf(0f) }
    val playhead = playhead(time, playing && dragging == null && settling == null && duration > 0 && time < duration, playbackRate, duration, travel)
    val loaded by animateFloatAsState(share(buffered), transition(300))
    val source = remember { MutableInteractionSource() }
    val focused = source.collectIsFocusedAsState().value && Zen.page.keyboard
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    val density = LocalDensity.current.density
    val pointed = !off && source.pointedAt()
    val rail = rememberRail(1, pointed || focused && !off, if (dragging != null) 0 else null)
    val to = share(playhead.at(duration))
    // Not sent where it has run on to by itself, nor, in another track, from where it was in the last.
    playhead.ran?.let { rail.place(0, share(it)) }
    if (playhead.isNew) rail.place(0, to)
    rail.follow(0, to)
    // Where the pointer is along the handle's run, 0 to 1.
    var pointer by remember { mutableFloatStateOf(0f) }
    val ahead by animateFloatAsState(if (pointed && dragging == null) 1f else 0f, transition(150))
    val said by animateFloatAsState(if (bubble && (pointed || dragging != null)) 1f else 0f, transition(150))
    val shade = remember { Paint() }
    val primary = t.primary.color()
    // Both times, and the bubble, are as wide as the length, so nothing shifts as they count.
    val measurer = rememberTextMeasurer()
    // CSS's ch: the plain "0" glyph's advance, whatever the figures are set to.
    val ch = LocalTextStyle.current.merge(TextStyles.xs).copy(fontFeatureSettings = null)
    val width = with(LocalDensity.current) { (measurer.measure("0", ch).multiParagraph.getLineRight(0) * formatDuration(duration).length).toDp() }

    val bar = @Composable { at: Modifier ->
        // Its bubble goes over what comes after it.
        Box(at.zIndex(1f).height(20.dp)) {
            Canvas(
                Modifier
                    .matchParentSize()
                    .then(if (off) Modifier.alpha(0.5f) else Modifier)
                    .onPreviewKeyEvent { e ->
                        if (off || e.type != KeyEventType.KeyDown || e.isShortcut) return@onPreviewKeyEvent false
                        val by = when (e.key) {
                            Key.DirectionUp -> 1
                            Key.DirectionDown -> -1
                            Key.DirectionRight -> if (rtl) -1 else 1
                            Key.DirectionLeft -> if (rtl) 1 else -1
                            else -> return@onPreviewKeyEvent false
                        }
                        val to = (time + by * KEY_STEP).coerceIn(0.0, duration)
                        dropped = to to currentTime
                        onSeek(to)
                        true
                    }
                    .pointerInput(rtl) {
                        val ends = SliderSize.Default.thumb.dp.toPx() / 2f
                        awaitPointerEventScope {
                            while (true) {
                                val x = awaitPointerEvent(PointerEventPass.Initial).changes.firstOrNull()?.position?.x ?: continue
                                val along = ((x - ends) / max(size.width - 2 * ends, 1f)).coerceIn(0f, 1f)
                                pointer = if (rtl) 1f - along else along
                            }
                        }
                    }
                    .rangeInput(
                        value = time.toFloat(),
                        onValueChange = { dragging = it.toDouble() },
                        onValueCommit = { v ->
                            dragging = null
                            dropped = v.toDouble() to currentTime
                            onSeek(v.toDouble())
                        },
                        onHold = { v -> dragging = v?.toDouble() },
                        onDrag = { place, _ -> rail.place(0, place) },
                        min = 0f,
                        max = if (duration > 0) duration.toFloat() else 1f,
                        step = null,
                        enabled = !off,
                        size = SliderSize.Default,
                        rtl = rtl,
                        label = label ?: m.seek,
                        valueText = { m.timeOf(formatDuration(time), formatDuration(duration)) },
                        source = source,
                    ),
            ) {
                val ends = SliderSize.Default.thumb.dp.toPx() / 2f
                travel[0] = size.width - 2 * ends
                val look = RailLook(
                    size = SliderSize.Default,
                    track = SolidColor(t.muted.color()),
                    fill = primary,
                    handle = primary,
                    tokens = t,
                    bare = true,
                    under = listOf(
                        loaded to t.tint.color(0.22f),
                        (ends + pointer * travel[0]) / size.width to t.tint.color(0.18f * ahead),
                    ),
                )
                drawRail(look, rail, listOf(share(playhead.shown(duration))), rtl, shade, ring = if (focused && !off) 0 else null)
            }
            if (said > 0f) {
                val over = dragging?.let { share(it) } ?: pointer
                Bubble(
                    formatDuration(dragging ?: (pointer * duration)),
                    width + 16.dp,
                    at = if (rtl) 1f - over else over,
                    shown = { said },
                )
            }
        }
    }
    val style = TextStyles.xs.merge(TextStyles.tabular)
    val muted = t.mutedForeground.color()
    if (times == SeekTimes.Below) {
        Column(modifier, verticalArrangement = Arrangement.spacedBy(4.dp)) {
            bar(Modifier.fillMaxWidth())
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(formatDuration(time), style = style, color = muted)
                Text(formatDuration(duration), style = style, color = muted)
            }
        }
    } else {
        Row(modifier, horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(formatDuration(time), Modifier.width(width), style = style, color = muted, align = TextAlign.End, softWrap = false)
            bar(Modifier.weight(1f))
            Text(formatDuration(duration), Modifier.width(width), style = style, color = muted, softWrap = false)
        }
    }
}

/** `text` on a small card over the bar, centred `at` of the way along the handle's run but never past the bar's ends. Solid: it's over whatever is there. */
@Composable
private fun Bubble(text: String, width: Dp, at: Float, shown: () -> Float) {
    val t = Zen.tokens
    Box(
        Modifier
            .layout { measurable, constraints ->
                val card = measurable.measure(Constraints.fixedWidth(width.roundToPx()))
                val ends = SliderSize.Default.thumb.dp.toPx() / 2f
                val wide = constraints.maxWidth
                val x = ends + at * (wide - 2 * ends) - card.width / 2f
                layout(wide, constraints.maxHeight) {
                    card.place(x.roundToInt().coerceAtMost(wide - card.width).coerceAtLeast(0), -card.height - 4.dp.roundToPx())
                }
            }
            .graphicsLayer {
                alpha = shown()
                translationY = (1f - shown()) * 4.dp.toPx()
            }
            // The slider says it already.
            .clearAndSetSemantics {}
            .box(
                Zen.radii.xl,
                fill = SolidColor(t.card.color()),
                border = SolidColor(t.tint.color(0.07f)),
                shadows = listOf(t.popupShadow),
            )
            .padding(vertical = 3.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(text, style = TextStyles.xs.merge(TextStyles.tabular), color = t.foreground.color(), softWrap = false)
    }
}

private val clock = TimeSource.Monotonic.markNow()

/** Where the track has got to: the time it was given, running on from then while it plays. */
private class Playhead(private var time: Double) {
    private var reported = time
    private var since = Duration.ZERO
    private var rate = 1.0
    private var length = -1.0
    private var on = false

    /** Drawn again when this changes. */
    var frame by mutableLongStateOf(0L)

    /** Where it had run on to by itself when it was last given a time. */
    var ran: Double? = null
        private set

    /** Whether that time was in another track, by its length. */
    var isNew = false
        private set

    fun at(duration: Double) =
        if (on) minOf(duration, time + (clock.elapsedNow() - since).toDouble(DurationUnit.SECONDS) * rate) else time

    /** [at], for the draw phase. */
    fun shown(duration: Double): Double {
        frame
        return at(duration)
    }

    fun pxPerSecond(travel: Float, duration: Double) = travel / duration * rate

    fun give(time: Double, on: Boolean, rate: Double, duration: Double) {
        val was = at(duration)
        ran = was.takeIf { this.on }
        isNew = length != duration
        val isFar = reported != time && abs(was - time) >= 0.15
        if (!on || !this.on || isNew || this.rate != rate || isFar) {
            this.time = time
            since = clock.elapsedNow()
            this.rate = rate
            frame = since.inWholeNanoseconds
        }
        reported = time
        length = duration
        this.on = on
    }
}

/**
 * The time, running on at `rate` between updates while `on`: an update close to where it's got
 * to (within 0.15s) doesn't set it back, so it moves on smoothly.
 */
@Composable
private fun playhead(time: Double, on: Boolean, rate: Double, duration: Double, travel: FloatArray): Playhead {
    val head = remember { Playhead(time) }
    head.give(time, on, rate, duration)
    if (on) LaunchedEffect(duration) {
        while (true) {
            withFrameNanos { head.frame = it }
            // The next frame once the handle has moved a quarter of a pixel: one every vsync, for a
            // whole song, would redraw the window 144 times a second on a desktop.
            val pxPerSecond = head.pxPerSecond(travel[0], duration)
            if (pxPerSecond > 0) delay((250 / pxPerSecond).toLong().coerceAtMost(1000))
        }
    }
    return head
}
