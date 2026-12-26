package dev.rinzai.zen.slider

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.Zen
import kotlin.math.max
import kotlin.math.roundToInt

/** Default: a 6px track, 10px in use, and a handle that's 20px wide to grab; Sm: thinner, with a smaller handle, for a compact control such as a volume slider. Named as FieldSize is. */
enum class SliderSize(private val thin: Float, private val thick: Float, internal val thumb: Float, private val round: Float, private val used: Float, private val narrow: Float, private val tall: Float, internal val border: Float) {
    Default(thin = 6f, thick = 10f, thumb = 20f, round = 14f, used = 16f, narrow = 8f, tall = 20f, border = 2f),
    Sm(thin = 4f, thick = 6f, thumb = 12f, round = 10f, used = 12f, narrow = 6f, tall = 16f, border = 1.5f);

    /** How tall the track is, from rest (0) to in use (1). */
    internal fun track(use: Float) = thin + (thick - thin) * use

    /** A handle's size: round, a little larger in use, narrow and tall while held. */
    internal fun handle(use: Float, held: Float): Size {
        val d = round + (used - round) * use
        return Size(d + (narrow - d) * held, d + (tall - d) * held)
    }
}

/**
 * A range slider: a thin rounded track, filled up to the value in the accent (or drawn with your own
 * `track`, e.g. a hue gradient), and a glowing handle. Pointed at, the track grows. It works as the
 * browser's range input does: press the track and the handle comes there, drag on; the arrow keys
 * step (Page Up/Down a tenth, Home and End to the ends). The handle follows a drag exactly, and
 * travels to a value it's sent to any other way. `step` null is CSS's "any": no snapping.
 * `onValueChange` runs while dragging, `onValueCommit` once the user lets go (and for each key).
 * 20dp tall at both sizes, as the area to grab; full width unless the modifier sets one.
 */
@Composable
fun Slider(
    value: Float,
    onValueChange: (Float) -> Unit,
    modifier: Modifier = Modifier,
    min: Float = 0f,
    max: Float = 100f,
    step: Float? = 1f,
    onValueCommit: ((Float) -> Unit)? = null,
    enabled: Boolean = true,
    size: SliderSize = SliderSize.Default,
    track: ((Float) -> Brush)? = null,
    thumbColor: Color? = null,
    label: String? = null,
    valueText: ((Float) -> String)? = null,
    source: MutableInteractionSource = remember { MutableInteractionSource() },
) {
    val t = Zen.tokens
    val focused = source.collectIsFocusedAsState().value && Zen.page.keyboard
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    val density = LocalDensity.current.density
    // While it's held it stays with the pointer, whatever value it's given.
    var held by remember { mutableStateOf<Float?>(null) }
    val to = listOf(if (max > min) (((held ?: value) - min) / (max - min)).coerceIn(0f, 1f) else 0f)
    val rail = rememberRail(1, enabled && (source.pointedAt() || focused), if (enabled && held != null) 0 else null)
    rail.follow(0, to[0])
    val shade = remember { Paint() }
    val primary = t.primary.color()
    val look = RailLook(
        size = size,
        track = track?.invoke(to[0]) ?: SolidColor(t.muted.color()),
        fill = if (track == null) primary else null,
        handle = thumbColor ?: primary,
        tokens = t,
    )
    Canvas(
        modifier
            .fillMaxWidth()
            .height(20.dp)
            .then(if (enabled) Modifier else Modifier.alpha(0.5f))
            .rangeInput(
                value, onValueChange, onValueCommit,
                onHold = { held = it },
                onDrag = { at, apart -> rail.drag(0, at, apart, density) },
                min, max, step, enabled, size, rtl, label, valueText, source,
            ),
    ) {
        drawRail(look, rail, to, rtl, shade, ring = if (focused && enabled) 0 else null)
    }
}

internal fun snap(v: Float, min: Float, max: Float, step: Float?): Float {
    val clamped = v.coerceIn(min, max)
    if (step == null || step <= 0f) return clamped
    return (min + ((clamped - min) / step).roundToInt() * step).coerceIn(min, max)
}

/** The steps between the ends, as accessibility services count them. */
internal fun steps(min: Float, max: Float, step: Float?) =
    if (step != null && step > 0f) (((max - min) / step).roundToInt() - 1).coerceAtLeast(0) else 0

/**
 * Where a key moves a thumb, as the range input moves: the arrows a step (reading direction for ←→),
 * Page Up/Down a tenth, Home and End to the ends; null for other keys.
 */
internal fun keyTarget(key: Key, current: Float, min: Float, max: Float, step: Float?, rtl: Boolean): Float? {
    val range = max - min
    val small = if (step == null || step <= 0f) range / 100f else step
    val big = max(small, range / 10f)
    val to = when (key) {
        Key.DirectionUp -> current + small
        Key.DirectionDown -> current - small
        Key.DirectionRight -> if (rtl) current - small else current + small
        Key.DirectionLeft -> if (rtl) current + small else current - small
        Key.PageUp -> current + big
        Key.PageDown -> current - big
        Key.MoveHome -> min
        Key.MoveEnd -> max
        else -> return null
    }
    return snap(to, min, max, step)
}
