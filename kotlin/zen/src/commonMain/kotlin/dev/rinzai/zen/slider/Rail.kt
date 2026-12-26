package dev.rinzai.zen.slider

import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Shadow
import dev.rinzai.zen.Spring
import dev.rinzai.zen.Sprung
import dev.rinzai.zen.Tokens
import dev.rinzai.zen.activeElement
import dev.rinzai.zen.boxShadow
import dev.rinzai.zen.coarsePointer
import dev.rinzai.zen.pressCursor
import dev.rinzai.zen.reducedMotion
import dev.rinzai.zen.ring
import kotlin.math.abs

/*
 * What Slider, RangeSlider and SeekBar share: a thin track that grows as it's pointed at, handles
 * that travel on Zen's spring, and a drag that they follow exactly. rail.tsx and sliding.rs do the same.
 */

/** Steps further apart than this (dp) are glided between as a handle is dragged; it can't be under the pointer all the way. */
private const val STOP = 8

/** How much of its glow a handle has at rest. */
private const val GLOW_AT_REST = 0.4f

private fun lerp(from: Float, to: Float, t: Float) = from + (to - from) * t

/** How a slider's handles move. Each has its place (0 to 1 along its run) and how far behind it still shows, so a drag or a track playing on can change the one while the other settles. */
@Stable
internal class Rail(handles: Int) {
    private val awake = Sprung(0f, Spring.Shape)
    private val behind = List(handles) { Sprung(0f, Spring.Shape) }
    private val holds = List(handles) { Sprung(0f, Spring.Shape) }
    private val places = arrayOfNulls<Float>(handles)
    private val all = behind + holds + awake

    /** With reduced motion, everything is where it goes at once. */
    internal var still = false

    val moving get() = all.any { it.moving }

    /** 0 at rest, 1 pointed at, focused or held. */
    val use get() = awake.value

    fun held(handle: Int) = holds[handle].value

    /** Where a handle going to `to` shows. */
    fun shown(handle: Int, to: Float) = (to + behind[handle].value).coerceIn(0f, 1f)

    /** Puts a handle at `at` at once, rather than have it travel there. */
    fun place(handle: Int, at: Float) {
        places[handle] = at
    }

    /** As it's dragged from step to step, `apart` px each. */
    fun drag(handle: Int, at: Float, apart: Float, density: Float) {
        if (apart <= STOP * density) place(handle, at)
    }

    /** Sets a handle off to `to`, if that's not its place. */
    fun follow(handle: Int, to: Float) {
        val was = places[handle]
        places[handle] = to
        if (still) behind[handle].settle()
        else if (was != null && was != to) behind[handle].push(was - to)
    }

    fun use(on: Boolean, held: Int?) {
        awake.send(if (on) 1f else 0f, still)
        holds.forEachIndexed { i, hold -> hold.send(if (held == i) 1f else 0f, still) }
    }

    fun step(now: Long) = all.forEach { it.step(now) }
}

/** The motion of a slider with so many handles, `held` the one being dragged; [Rail.follow] sends each where it goes. Its values are for drawing by. */
@Composable
internal fun rememberRail(handles: Int, inUse: Boolean, held: Int?): Rail {
    val rail = remember { Rail(handles) }
    rail.still = reducedMotion()
    rail.use(inUse || held != null, held)
    LaunchedEffect(rail) {
        snapshotFlow { rail.moving }.collect { moving -> while (moving && rail.moving) withFrameNanos(rail::step) }
    }
    return rail
}

/** Whether the pointer rests over it: a finger doesn't. */
@Composable
internal fun MutableInteractionSource.pointedAt() = collectIsHoveredAsState().value && !coarsePointer

/** What a slider draws besides its handles: see [drawRail]. */
internal class RailLook(
    val size: SliderSize,
    /** The whole track's. */
    val track: Brush,
    /** Between the handles, or from the start to the only one; none where the track is the owner's. */
    val fill: Color?,
    val handle: Color,
    val tokens: Tokens,
    /** No handle at rest: the fill runs from end to end, and ends round. */
    val bare: Boolean = false,
    /** Behind the fill, from the start: a share of the track, and its colour. */
    val under: List<Pair<Float, Color>> = emptyList(),
)

/**
 * A slider's track, what's filled of it and its handles, going to `to`. `ring` is the handle with
 * the keyboard's focus, `top` the one over the others.
 */
internal fun DrawScope.drawRail(look: RailLook, rail: Rail, to: List<Float>, rtl: Boolean, shade: Paint, ring: Int? = null, top: Int = 0) {
    val use = rail.use
    val h = look.size.track(use).dp.toPx()
    val ends = look.size.thumb.dp.toPx() / 2f
    val inset = if (look.bare) lerp(look.size.track(0f).dp.toPx() / 2f, ends, use) else ends
    val middle = size.height / 2f
    fun flip(x: Float) = if (rtl) size.width - x else x
    fun centre(i: Int) = inset + rail.shown(i, to[i]) * (size.width - 2 * inset)
    fun strip(from: Float, until: Float) = Offset(if (rtl) size.width - until else from, middle - h / 2f) to Size((until - from).coerceAtLeast(0f), h)
    val round = CornerRadius(h / 2f)
    val whole = Path().apply { addRoundRect(RoundRect(0f, middle - h / 2f, size.width, middle + h / 2f, round)) }
    drawPath(whole, look.track)
    clipPath(whole) {
        for ((share, color) in look.under) {
            if (share <= 0f) continue
            val (at, box) = strip(0f, (share * size.width).coerceIn(minOf(h, size.width), size.width))
            drawRoundRect(color, at, box, round)
        }
        if (look.fill != null) {
            val last = centre(to.lastIndex)
            val (at, box) = strip(if (to.size > 1) centre(0) else 0f, last)
            drawRect(look.fill, at, box)
            // Its round end, never wider than the handle over it.
            if (look.bare) drawCircle(look.fill, minOf(h, look.size.handle(use, rail.held(0)).width.dp.toPx()) / 2f, Offset(flip(last), middle))
        }
    }
    val shown = if (look.bare) use.coerceAtLeast(0f) else 1f
    if (shown < 0.01f) return
    val glow = 0.8f * look.tokens.glowK * lerp(GLOW_AT_REST, 1f, use.coerceIn(0f, 1f))
    val shadows = listOf(ring(Color.Black.copy(alpha = 0.3f), 1f), Shadow(blur = 16f, color = look.tokens.glow.color(glow)))
    val focus = ring(look.tokens.ring.color(0.4f), 4f)
    for (i in to.indices.sortedBy { it == top }) {
        val handle = look.size.handle(use, rail.held(i))
        val centre = Offset(flip(centre(i)), middle)
        val box = Size(handle.width.dp.toPx(), handle.height.dp.toPx())
        scale(shown, centre) {
            drawThumb(centre, box, look.size.border.dp.toPx(), look.handle, shade, shadows, if (ring == i) focus else null)
        }
    }
}

/** The glowing handle: a disc, or a pill, with a white border, its shadows, and the focus ring outside. */
internal fun DrawScope.drawThumb(
    center: Offset,
    size: Size,
    border: Float,
    fill: Color,
    shade: Paint,
    shadows: List<Shadow>,
    ring: Shadow?,
) {
    val r = size.minDimension / 2f
    val at = Offset(center.x - size.width / 2f, center.y - size.height / 2f)
    val outline = Outline.Rounded(RoundRect(at.x, at.y, at.x + size.width, at.y + size.height, CornerRadius(r)))
    for (s in (listOfNotNull(ring) + shadows).asReversed()) boxShadow(outline, s, shade)
    drawRoundRect(fill, at, size, CornerRadius(r))
    drawRoundRect(
        Color.White,
        Offset(at.x + border / 2f, at.y + border / 2f),
        Size(size.width - border, size.height - border),
        CornerRadius(r - border / 2f),
        style = Stroke(border),
    )
}

/**
 * Works one value from the pointer, the keyboard and assistive tech, as the browser's range input
 * does. `onHold` has the value while it's held, from the press on, and null once let go; `onDrag`
 * hears of each place (0 to 1) the pointer takes the handle to, before the change, with how many px
 * apart the steps are.
 */
@Composable
internal fun Modifier.rangeInput(
    value: Float,
    onValueChange: (Float) -> Unit,
    onValueCommit: ((Float) -> Unit)?,
    onHold: (Float?) -> Unit,
    onDrag: (at: Float, apart: Float) -> Unit,
    min: Float,
    max: Float,
    step: Float?,
    enabled: Boolean,
    size: SliderSize,
    rtl: Boolean,
    label: String?,
    valueText: ((Float) -> String)?,
    source: MutableInteractionSource,
): Modifier {
    val current by rememberUpdatedState(value)
    val change by rememberUpdatedState(onValueChange)
    val commit by rememberUpdatedState(onValueCommit)
    val hold by rememberUpdatedState(onHold)
    val drag by rememberUpdatedState(onDrag)
    val range = max - min
    fun fraction(v: Float) = if (range > 0f) ((v - min) / range).coerceIn(0f, 1f) else 0f
    return this
        .pointerHoverIcon(pressCursor(enabled))
        .semantics {
            if (label != null) contentDescription = label
            progressBarRangeInfo = ProgressBarRangeInfo(value, min..max, steps(min, max, step))
            valueText?.let { stateDescription = it(value) }
            if (!enabled) disabled()
            setProgress { to ->
                val v = snap(to, min, max, step)
                change(v)
                commit?.invoke(v)
                true
            }
        }
        .onKeyEvent { e ->
            if (!enabled || e.type != KeyEventType.KeyDown) return@onKeyEvent false
            val v = keyTarget(e.key, current, min, max, step, rtl) ?: return@onKeyEvent false
            if (v != current) change(v)
            commit?.invoke(v)
            true
        }
        .activeElement()
        .hoverable(source, enabled)
        .focusable(enabled, source)
        .pointerInput(enabled, min, max, step, rtl, size) {
            if (!enabled) return@pointerInput
            val r = size.thumb.dp.toPx() / 2f
            fun travel() = this.size.width - 2 * r
            fun at(x: Float): Float {
                if (travel() <= 0f) return min
                val p = ((x - r) / travel()).coerceIn(0f, 1f)
                return snap(min + (if (rtl) 1f - p else p) * range, min, max, step)
            }
            fun centre(v: Float) = r + (if (rtl) 1f - fraction(v) else fraction(v)) * travel()
            awaitEachGesture {
                val down = awaitFirstDown()
                val c = centre(current)
                // On the handle, it's grabbed where it's held; on the track, it comes there.
                val grab = if (abs(down.position.x - c) <= r) down.position.x - c else 0f
                var v = at(down.position.x - grab)
                hold(v)
                if (v != current) change(v)
                down.consume()
                try {
                    while (true) {
                        val e = awaitPointerEvent()
                        val p = e.changes.firstOrNull { it.id == down.id } ?: break
                        if (!p.pressed) break
                        if (p.positionChange() != Offset.Zero) {
                            val next = at(p.position.x - grab)
                            if (next != v) {
                                v = next
                                drag(fraction(v), if (step == null || range <= 0f) 0f else step / range * travel())
                                hold(v)
                                change(v)
                            }
                            p.consume()
                        }
                    }
                } finally {
                    hold(null)
                }
                commit?.invoke(v)
            }
        }
}
