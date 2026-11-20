package dev.rinzai.zen.numberfield

import dev.rinzai.zen.pressCursor
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.FieldSize
import dev.rinzai.zen.Icon
import dev.rinzai.zen.LocalMessages
import dev.rinzai.zen.NumberOptions
import dev.rinzai.zen.BidiMarks
import dev.rinzai.zen.numberSymbols
import dev.rinzai.zen.toAsciiDigits
import dev.rinzai.zen.NumberStyle
import dev.rinzai.zen.TextStyles
import dev.rinzai.zen.Zen
import dev.rinzai.zen.box
import dev.rinzai.zen.coarsePointer
import dev.rinzai.zen.codePoints
import dev.rinzai.zen.formatNumber
import dev.rinzai.zen.icons.Icons
import dev.rinzai.zen.input.InputGroup
import dev.rinzai.zen.input.InputGroupAddon
import dev.rinzai.zen.input.InputGroupInput
import dev.rinzai.zen.locale
import dev.rinzai.zen.plainSpaces
import dev.rinzai.zen.radii
import kotlin.math.abs
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sign

/** How a NumberField's number changed: a step (with what it adds), typing, or Home/End. */
sealed interface NumberFieldChange {
    data class Step(val delta: Double) : NumberFieldChange
    data object Input : NumberFieldChange
    data object Limit : NumberFieldChange
}

/**
 * A number to type or step: − and + on either side, ↑↓ by `step`, Page Up and Page Down by
 * `largeStep`, Home and End to `min` and `max`. Shown in the locale's way (`format`: a
 * percentage, a unit, decimals) and read back from what's typed in it, digits, separators and
 * all. Kept within `min` and `max` once you leave the field; empty is null.
 *
 * Each change says how it came about: a Step (with its delta) for − +, ↑↓ and Page Up/Down,
 * Input for typing, Limit for Home and End. So a step can be sent on as a step, and the number
 * kept by whoever owns it. `onValueCommit` hears each finished change: each step, and what's
 * typed on Enter or on leaving the field.
 */
@Composable
fun NumberField(
    value: Double?,
    onValueChange: (Double?, NumberFieldChange) -> Unit,
    modifier: Modifier = Modifier,
    onValueCommit: ((Double?, NumberFieldChange) -> Unit)? = null,
    min: Double? = null,
    max: Double? = null,
    step: Double = 1.0,
    largeStep: Double = step * 10,
    format: NumberOptions = NumberOptions(),
    locale: String? = null,
    label: String? = null,
    size: FieldSize = FieldSize.Default,
    invalid: Boolean = false,
    enabled: Boolean = true,
) {
    val m = LocalMessages.current
    val loc = locale(locale)
    // A step of 0 or less is no step; a max below min is min, as in a native range.
    val step = step.takeIf { it > 0 && it.isFinite() } ?: 1.0
    val largeStep = largeStep.takeIf { it > 0 && it.isFinite() } ?: (step * 10)
    val max = if (min != null && max != null && max < min) min else max
    val reader = remember(loc, format) { NumberReader(loc, format) }
    val current by rememberUpdatedState(value)
    val change by rememberUpdatedState(onValueChange)
    val commit by rememberUpdatedState(onValueCommit)
    // What's typed, while the field has focus; otherwise the value, formatted.
    var draft by remember { mutableStateOf<String?>(null) }
    var typed by remember { mutableStateOf(false) }
    val clamp = { n: Double -> min(max ?: Double.POSITIVE_INFINITY, max(min ?: Double.NEGATIVE_INFINITY, n)) }

    val set = { n: Double?, details: NumberFieldChange ->
        change(n, details)
        commit?.invoke(n, details)
        typed = false
        draft = null
    }
    val finish = finish@{
        if (!typed) return@finish
        // What's typed, not `value`: an owner may take up only finished changes.
        val read = draft?.let { reader.parse(it) }
        val was = if (read?.isNaN() == true || draft == null) current else read
        val n = was?.let(clamp)
        if (n != current) change(n, NumberFieldChange.Input)
        commit?.invoke(n, NumberFieldChange.Input)
        typed = false
    }
    val by = { delta: Double ->
        val from = current ?: if (delta > 0) (min ?: 0.0) - delta else (max ?: 0.0) - delta
        // In whole steps from `min` (or 0), without float drift: 0.1 + 0.2 is 0.3.
        val base = min ?: 0.0
        val digits = max(places(step), places(base))
        val onStep = { k: Double -> fixed(base + k * step, digits) }
        // At the steps' and `from`'s places, the sum is exact even when `delta` drifts (0.57 * 10 is 5.699999999999999).
        val target = fixed(from + delta, max(digits, places(from)))
        // The step nearest the target, or the one before it when that's past it: 2.5 goes up to 3, not 4.
        val k = jsRound((target - base) / step)
        val past = if (delta > 0) onStep(k) > target else onStep(k) < target
        set(clamp(onStep(if (past) k - sign(delta) else k)), NumberFieldChange.Step(delta))
    }
    val shown = draft ?: current?.let { reader.format(it) } ?: ""

    InputGroup(modifier, size, invalid, contentPadding = PaddingValues(horizontal = 4.dp)) {
        InputGroupAddon {
            Step(m.decrease, Icons.MinusMicro, enabled && !(current != null && min != null && current!! <= min)) { by(-step) }
        }
        InputGroupInput(
            shown,
            { text ->
                draft = text
                typed = true
                val n = reader.parse(text)
                if (n?.isNaN() != true) change(n, NumberFieldChange.Input)
            },
            Modifier
                .onFocusChanged {
                    if (it.isFocused && draft == null) draft = shown
                    else if (!it.isFocused && draft != null) {
                        draft = null
                        finish()
                    }
                }
                .onPreviewKeyEvent { e ->
                    if (e.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                    if (e.key == Key.Enter || e.key == Key.NumPadEnter) {
                        finish()
                        draft = null
                        return@onPreviewKeyEvent false
                    }
                    val to: (() -> Unit) = when (e.key) {
                        Key.DirectionUp -> ({ by(step) })
                        Key.DirectionDown -> ({ by(-step) })
                        Key.PageUp -> ({ by(largeStep) })
                        Key.PageDown -> ({ by(-largeStep) })
                        Key.MoveHome -> min?.let { lo -> { set(lo, NumberFieldChange.Limit) } }
                        Key.MoveEnd -> max?.let { hi -> { set(hi, NumberFieldChange.Limit) } }
                        else -> null
                    } ?: return@onPreviewKeyEvent false
                    to()
                    true
                }
                .semantics {
                    current?.let { stateDescription = reader.format(it) }
                    customActions = listOf(
                        CustomAccessibilityAction(m.increase) { by(step); true },
                        CustomAccessibilityAction(m.decrease) { by(-step); true },
                    )
                },
            label = label,
            enabled = enabled,
            style = TextStyles.tabular.merge(TextStyle(textAlign = TextAlign.Center)),
        )
        InputGroupAddon {
            Step(m.increase, Icons.PlusMicro, enabled && !(current != null && max != null && current!! >= max)) { by(step) }
        }
    }
}

/** − or +: out of the tab order (the arrow keys do the same), and a press leaves focus in the input. */
@Composable
private fun Step(label: String, icon: ImageVector, enabled: Boolean, onStep: () -> Unit) {
    val t = Zen.tokens
    val source = remember { MutableInteractionSource() }
    val hovered by source.collectIsHoveredAsState()
    val lit = hovered && enabled && !coarsePointer
    val step by rememberUpdatedState(onStep)
    Box(
        Modifier
            .size(28.dp)
            .alpha(if (enabled) 1f else 0.4f)
            .hoverable(source, enabled)
            .pointerHoverIcon(pressCursor(enabled))
            .box(Zen.radii.md, fill = if (lit) SolidColor(t.tint.color(0.08f)) else null)
            .pointerInput(enabled) { detectTapGestures { if (enabled) step() } }
            .semantics {
                contentDescription = label
                role = Role.Button
                if (enabled) onClick { step(); true } else disabled()
            },
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, size = 16.dp, color = if (lit) t.foreground.color() else t.mutedForeground.color())
    }
}

/** Math.round: halves up, toward +∞ (Kotlin's round goes to even). */
private fun jsRound(x: Double) = floor(x + 0.5)

/** Decimal places of `n` as JavaScript writes it (0.0025 has 4, 1 has none). */
private fun places(n: Double) = formatNumber(abs(n), "en", NumberOptions(maximumFractionDigits = 20, useGrouping = false)).substringAfter('.', "").length

private fun fixed(n: Double, decimals: Int) = formatNumber(n, "en", NumberOptions(maximumFractionDigits = decimals, useGrouping = false)).toDouble()

private val Signs = setOf("-", "−", "+")
private fun String.isDigit() = length == 1 && this[0] in '0'..'9'
private fun String.isSpace() = isNotEmpty() && all(Char::isWhitespace)

/** Formats numbers for a locale, and reads them back from text typed that way. */
private class NumberReader(private val locale: String, private val options: NumberOptions) {
    private val symbols = numberSymbols(locale)
    /** What the format itself writes around the number: a % sign, a unit, a currency. */
    private val affix = codePoints(toAsciiDigits(format(-1234567.5) + format(1234567.5)))
        .filter { !it.isDigit() && !it.isSpace() && it !in Signs && it !in BidiMarks && it != symbols.decimal && it != symbols.group }
        .toSet()

    fun format(n: Double) = plainSpaces(formatNumber(n, locale, options))

    /**
     * The number in the text, null when it's empty, or NaN when it isn't a number (yet). It takes
     * digits in any script, the locale's grouping (or spaces) between whole digits, its decimal
     * separator, a sign before them, and what the format writes around the number; any other
     * character means it isn't a number.
     */
    fun parse(text: String): Double? {
        val chars = codePoints(toAsciiDigits(text)).filter { it !in BidiMarks }
        if (chars.all { it.isSpace() }) return null
        val around = { c: String -> c.isSpace() || c in affix }
        var start = 0
        var negative = false
        while (start < chars.size) {
            val c = chars[start]
            if (c == "-" || c == "−") {
                if (negative) return Double.NaN
                negative = true
            } else if (c != "+" && !around(c)) break
            start++
        }
        var end = chars.size
        while (end > start && around(chars[end - 1])) end--
        val whole = StringBuilder()
        var fraction: StringBuilder? = null
        var afterDigit = false
        for (c in chars.subList(start, end)) {
            when {
                c.isDigit() -> {
                    (fraction ?: whole).append(c)
                    afterDigit = true
                }
                afterDigit && c == symbols.decimal && fraction == null -> {
                    fraction = StringBuilder()
                    afterDigit = false
                }
                afterDigit && fraction == null && (c == symbols.group || c.isSpace()) -> afterDigit = false
                else -> return Double.NaN
            }
        }
        if (!afterDigit) return Double.NaN
        val plain = (if (negative) "-" else "") + whole + (fraction?.let { ".$it" } ?: "")
        // Hundredths in decimal, so 33.3% is 0.333, not 33.3 / 100 (0.33299999999999996).
        return (if (options.style == NumberStyle.Percent) "${plain}e-2" else plain).toDouble()
    }
}
