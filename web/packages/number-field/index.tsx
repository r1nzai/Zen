import InputGroup, { InputGroupAddon, InputGroupInput } from '@zen/input-group';
import MinusMicro from '@zen/icons/micro/minus';
import PlusMicro from '@zen/icons/micro/plus';
import { useLocale, useMessages } from '@zen/locale-provider';
import { cx } from '@zen/utils/cx';
import { plainSpaces } from '@zen/utils/date';
import { numberFormat } from '@zen/utils/intl';
import { BIDI_MARKS, numberSymbols, toAsciiDigits } from '@zen/utils/numerals';
import { FormValue } from '@zen/utils/form-value';
import { type FieldSize } from '@zen/utils/styles';
import { useControllable } from '@zen/utils/useControllable';
import { ComponentProps, ReactNode, useMemo, useRef, useState } from 'react';

/**
 * A number to type or step: − and + on either side, ↑↓ by `step`, Page Up and
 * Page Down by `largeStep`, Home and End to `min` and `max`. Shown in the
 * locale's way (`formatOptions`: a percentage, a unit, decimals) and read back
 * from what's typed in it, digits, separators and all. Kept within `min` and
 * `max` once you leave the field; empty is null.
 *
 * Each change says how it came about: `{ reason: 'step', delta }` for − +,
 * ↑↓ and Page Up/Down, `'input'` for typing, `'limit'` for Home and End. So a
 * step can be sent on as a step, and the number kept by whoever owns it.
 * `onValueCommit` fires once per finished change: each step, and what's typed
 * on Enter or on leaving the field.
 */
export default function NumberField({
    value: valueProp,
    defaultValue = null,
    onValueChange,
    onValueCommit,
    min,
    max: maxProp,
    step: stepProp = 1,
    largeStep: largeStepProp,
    formatOptions,
    locale: localeProp,
    name,
    size = 'default',
    invalid,
    disabled,
    className,
    onFocus,
    onBlur,
    onKeyDown,
    ...rest
}: NumberFieldProps) {
    const m = useMessages();
    const locale = useLocale(localeProp);
    // A step of 0 or less is no step; a max below min is min, as in a native range.
    const step = stepProp > 0 && Number.isFinite(stepProp) ? stepProp : 1;
    const largeStep =
        largeStepProp !== undefined && largeStepProp > 0 && Number.isFinite(largeStepProp) ? largeStepProp : step * 10;
    const max = min !== undefined && maxProp !== undefined && maxProp < min ? min : maxProp;
    const [value, setOwn, reset] = useControllable(valueProp, defaultValue, undefined);
    const number = useMemo(() => new NumberReader(locale, formatOptions), [locale, formatOptions]);
    // What's typed, while the field has focus; otherwise the value, formatted.
    const [draft, setDraft] = useState<string | null>(null);
    const typed = useRef(false);
    const clamp = (n: number) => Math.min(max ?? Infinity, Math.max(min ?? -Infinity, n));

    const change = (n: number | null, details: NumberFieldChange) => {
        setOwn(n);
        onValueChange?.(n, details);
    };
    const set = (n: number | null, details: NumberFieldChange) => {
        change(n, details);
        onValueCommit?.(n, details);
        typed.current = false;
        setDraft(null);
    };
    const finish = () => {
        if (!typed.current) return;
        // What's typed, not `value`: an owner may take up only finished changes.
        const read = draft === null ? undefined : number.parse(draft);
        const was = read === undefined ? value : read;
        const n = was === null ? null : clamp(was);
        if (n !== value) change(n, { reason: 'input' });
        onValueCommit?.(n, { reason: 'input' });
        typed.current = false;
    };

    const by = (delta: number) => {
        const from = value ?? (delta > 0 ? (min ?? 0) - delta : (max ?? 0) - delta);
        // In whole steps from `min` (or 0), without float drift: 0.1 + 0.2 is 0.3.
        const base = min ?? 0;
        const digits = Math.max(places(step), places(base));
        const onStep = (k: number) => decimal(base + k * step, digits);
        // At the steps' and `from`'s places, the sum is exact even when `delta` drifts (0.57 * 10 is 5.699999999999999).
        const target = decimal(from + delta, Math.max(digits, places(from)));
        // The step nearest the target, or the one before it when that's past it: 2.5 goes up to 3, not 4.
        const k = Math.round((target - base) / step);
        const past = delta > 0 ? onStep(k) > target : onStep(k) < target;
        set(clamp(onStep(past ? k - Math.sign(delta) : k)), { reason: 'step', delta });
    };
    const shown = draft ?? (value === null ? '' : number.format(value));

    return (
        <InputGroup size={size} invalid={invalid} className={cx('zen__number-field px-1', className)}>
            <InputGroupAddon>
                <Step
                    label={m.decrease}
                    disabled={disabled || (value !== null && min !== undefined && value <= min)}
                    onStep={() => by(-step)}
                >
                    <MinusMicro />
                </Step>
            </InputGroupAddon>
            <InputGroupInput
                role="spinbutton"
                inputMode={(formatOptions?.maximumFractionDigits ?? 1) > 0 || (min ?? -1) < 0 ? 'decimal' : 'numeric'}
                autoComplete="off"
                aria-valuenow={value ?? undefined}
                aria-valuemin={min}
                aria-valuemax={max}
                aria-valuetext={value === null ? undefined : number.format(value)}
                disabled={disabled}
                {...rest}
                value={shown}
                onFocus={(e) => {
                    onFocus?.(e);
                    setDraft(shown);
                }}
                onChange={(e) => {
                    setDraft(e.target.value);
                    typed.current = true;
                    const n = number.parse(e.target.value);
                    if (n !== undefined) change(n, { reason: 'input' });
                }}
                onBlur={(e) => {
                    onBlur?.(e);
                    setDraft(null);
                    finish();
                }}
                onKeyDown={(e) => {
                    onKeyDown?.(e);
                    if (e.key === 'Enter' && !e.defaultPrevented) {
                        finish();
                        setDraft(null);
                        return;
                    }
                    const to = {
                        ArrowUp: () => by(step),
                        ArrowDown: () => by(-step),
                        PageUp: () => by(largeStep),
                        PageDown: () => by(-largeStep),
                        Home: min === undefined ? undefined : () => set(min, { reason: 'limit' }),
                        End: max === undefined ? undefined : () => set(max, { reason: 'limit' }),
                    }[e.key];
                    if (!to || e.defaultPrevented) return;
                    e.preventDefault();
                    to();
                }}
                className="text-center tabular-nums"
            />
            <InputGroupAddon>
                <Step
                    label={m.increase}
                    disabled={disabled || (value !== null && max !== undefined && value >= max)}
                    onStep={() => by(step)}
                >
                    <PlusMicro />
                </Step>
            </InputGroupAddon>
            <FormValue name={name} value={value === null ? '' : String(value)} onReset={reset} />
        </InputGroup>
    );
}

/** − or +: out of the tab order (the arrow keys do the same). */
function Step({
    label,
    disabled,
    onStep,
    children,
}: {
    label: string;
    disabled?: boolean;
    onStep: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            tabIndex={-1}
            aria-label={label}
            disabled={disabled}
            // Keep focus in the input, so typing carries on after a press.
            onMouseDown={(e) => e.preventDefault()}
            onClick={onStep}
            className="text-muted-foreground hover:bg-tint/[0.08] hover:text-foreground grid size-7 cursor-pointer place-items-center rounded-md transition-colors disabled:cursor-not-allowed disabled:opacity-40"
        >
            {children}
        </button>
    );
}

/** Decimal places of `n` written out in full: 1e-7 has 7. */
const places = (n: number) =>
    (numberFormat('en', { maximumFractionDigits: 20, useGrouping: false }).format(Math.abs(n)).split('.')[1] ?? '')
        .length;
/** `n` rounded to `digits` decimal places: the decimal a float sum meant. */
const decimal = (n: number, digits: number) => Number(n.toFixed(digits));

const SIGNS = new Set(['-', '−', '+']);
const SPACE = /\s/;
const DIGIT = /\d/;

/** Formats numbers for a locale, and reads them back from text typed that way. */
class NumberReader {
    private readonly formatter: Intl.NumberFormat;
    private readonly decimal: string;
    private readonly group: string;
    /** What the format itself writes around the number: a % sign, a unit, a currency. */
    private readonly affix: Set<string>;
    private readonly percent: boolean;

    constructor(locale: string, options?: Intl.NumberFormatOptions) {
        this.formatter = numberFormat(locale, options);
        ({ decimal: this.decimal, group: this.group } = numberSymbols(locale));
        const written = toAsciiDigits(this.format(-1234567.5) + this.format(1234567.5)).replace(BIDI_MARKS, '');
        this.affix = new Set(
            Array.from(written).filter(
                (c) => !DIGIT.test(c) && !SPACE.test(c) && !SIGNS.has(c) && c !== this.decimal && c !== this.group,
            ),
        );
        this.percent = options?.style === 'percent';
    }

    format(n: number) {
        return plainSpaces(this.formatter.format(n));
    }

    /**
     * The number in the text, null when it's empty, or undefined when it isn't a number (yet). It
     * takes digits in any script, the locale's grouping (or spaces) between whole digits, its
     * decimal separator, a sign before them, and what the format writes around the number; any
     * other character means it isn't a number.
     */
    parse(text: string): number | null | undefined {
        const chars = Array.from(toAsciiDigits(text).replace(BIDI_MARKS, ''));
        if (chars.every((c) => SPACE.test(c))) return null;
        const around = (c: string) => SPACE.test(c) || this.affix.has(c);
        let start = 0;
        let negative = false;
        for (; start < chars.length; start++) {
            const c = chars[start];
            if (c === '-' || c === '−') {
                if (negative) return undefined;
                negative = true;
            } else if (c !== '+' && !around(c)) break;
        }
        let end = chars.length;
        while (end > start && around(chars[end - 1])) end--;
        let whole = '';
        let fraction: string | null = null;
        let afterDigit = false;
        for (const c of chars.slice(start, end)) {
            if (DIGIT.test(c)) {
                if (fraction === null) whole += c;
                else fraction += c;
                afterDigit = true;
            } else if (afterDigit && c === this.decimal && fraction === null) {
                fraction = '';
                afterDigit = false;
            } else if (afterDigit && fraction === null && (c === this.group || SPACE.test(c))) {
                afterDigit = false;
            } else return undefined;
        }
        if (!afterDigit) return undefined;
        const plain = `${negative ? '-' : ''}${whole}${fraction === null ? '' : `.${fraction}`}`;
        // Hundredths in decimal, so 33.3% is 0.333, not 33.3 / 100 (0.33299999999999996).
        return Number(this.percent ? `${plain}e-2` : plain);
    }
}

/** How a NumberField's number changed: a step (with what it adds), typing, or Home/End. */
export type NumberFieldChange = { reason: 'step'; delta: number } | { reason: 'input' | 'limit' };

export interface NumberFieldProps extends Omit<
    ComponentProps<'input'>,
    'value' | 'defaultValue' | 'size' | 'min' | 'max' | 'step' | 'onChange'
> {
    /** The number, or null for empty, when you keep it. */
    value?: number | null;
    /** The first number, when the field keeps its own. */
    defaultValue?: number | null;
    /** Every change, typing included; `details` says how it came about. */
    onValueChange?: (value: number | null, details: NumberFieldChange) => void;
    /** Each finished change: a step, Home or End, or what's typed, on Enter or on leaving the field. */
    onValueCommit?: (value: number | null, details: NumberFieldChange) => void;
    min?: number;
    max?: number;
    /** What ↑↓ and − + add or take away: more than 0. Default 1. */
    step?: number;
    /** What Page Up and Page Down do. Default ten steps. */
    largeStep?: number;
    /** How it's shown, as for Intl.NumberFormat: { style: 'percent' }, { maximumFractionDigits: 2 }, a unit. */
    formatOptions?: Intl.NumberFormatOptions;
    /** Defaults to the LocaleProvider's. */
    locale?: string;
    /** Form field name: the number is submitted under it. */
    name?: string;
    /** Height, matching Button's. */
    size?: FieldSize;
    /** Show the field in its error state. */
    invalid?: boolean;
}
