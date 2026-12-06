import { useLocale, useMessages } from '@zen/locale-provider';
import InputGroup, { InputGroupAddon, InputGroupInput } from '@zen/input-group';
import { type FieldSize } from '@zen/utils/styles';
import Menu, { MenuContent, MenuItem, MenuSeparator, MenuTrigger } from '@zen/menu';
import Spinner from '@zen/spinner';
import { cx } from '@zen/utils/cx';
import { FormValue } from '@zen/utils/form-value';
import { useControllable } from '@zen/utils/useControllable';
import { FieldChevron } from '@zen/utils/field-chevron';
import { convertMinor, type ForeignAmount, isRateTable, rateBetween, type RateTable } from '@zen/utils/fx';
import { formatDate, toDate } from '@zen/utils/date';
import {
    currencyCode,
    currencySymbol,
    formatAmount,
    formatMoney,
    minorDigits,
    type Money,
    parseMoneyInput,
} from '@zen/utils/money';
import { AlertIcon, InfoIcon } from '@zen/utils/status-icons';
import {
    ChangeEvent,
    ComponentProps,
    KeyboardEvent,
    ReactNode,
    useEffect,
    useEffectEvent,
    useId,
    useState,
} from 'react';

/**
 * Amount input in one currency. Shows grouped digits for the locale (1,52,000
 * for en-IN) and accepts shorthand: 1.5L, 2cr, 10k, 1.2m, and sums: 120+45.50,
 * 3*12.99. `onValueChange` reports every keystroke; blur or Enter tidies the
 * text and commits (`onValueCommit`); Escape goes back. Values are integer
 * minor units (paise, cents), or null when empty.
 *
 * With `convert`, the symbol becomes a currency switch: type an amount in e.g.
 * USD and it's converted at the rates you load (in the browser; the amount is
 * never sent anywhere). Replace the symbol with `start`, or build your own field
 * from useMoneyInput, MoneyCurrencyMenu and MoneyConversionHint.
 */
export default function MoneyInput({
    value,
    defaultValue,
    onValueChange,
    onValueCommit,
    currency,
    locale,
    allowNegative,
    allowEmpty,
    onCancel,
    convert,
    start,
    end,
    compact = false,
    size,
    disabled = false,
    className,
    onBlur,
    onKeyDown,
    'aria-describedby': describedBy,
    name,
    ...input
}: MoneyInputProps) {
    const money = useMoneyInput({
        value,
        defaultValue,
        onValueChange,
        onValueCommit,
        currency,
        locale,
        allowNegative,
        allowEmpty,
        onCancel,
        convert,
    });
    const foreign = !!money.conversion?.foreign;
    return (
        <div className={cx('zen__money-input flex flex-col gap-1', className)}>
            <InputGroup
                invalid={!!money.error}
                size={size}
                data-foreign={foreign || undefined}
                className={cx(compact && 'h-7', 'data-foreign:border-primary/50')}
            >
                {start ??
                    (money.conversion && !disabled ? (
                        <MoneyCurrencyMenu money={money} />
                    ) : (
                        <InputGroupAddon aria-hidden data-slot="symbol">
                            {money.symbol}
                        </InputGroupAddon>
                    ))}
                <InputGroupInput
                    {...input}
                    {...money.inputProps}
                    // Yours run as well as its own.
                    onBlur={(e) => {
                        money.inputProps.onBlur();
                        onBlur?.(e);
                    }}
                    onKeyDown={(e) => {
                        money.inputProps.onKeyDown(e);
                        onKeyDown?.(e);
                    }}
                    aria-describedby={cx(money.inputProps['aria-describedby'], describedBy) || undefined}
                    disabled={disabled}
                    className={cx('tabular-nums', compact ? 'text-end' : 'text-start')}
                />
                {end}
            </InputGroup>
            <FormValue name={name} value={money.value === null ? '' : String(money.value)} onReset={money.reset} />
            {money.error ? (
                <p
                    id={money.errorId}
                    role="alert"
                    className="text-destructive mt-0! flex items-center gap-1.5 text-xs font-medium"
                >
                    <AlertIcon className="shrink-0" />
                    {money.error}
                </p>
            ) : (
                <MoneyConversionHint money={money} />
            )}
        </div>
    );
}

/**
 * The currency switch for a converting field (`convert`): shows the symbol, or
 * the code of the foreign currency being typed in, and opens a menu of your
 * currency and the ones with a rate. Put it in an InputGroup's start slot.
 */
export function MoneyCurrencyMenu({ money, className }: { money: MoneyInputState; className?: string }) {
    const c = money.conversion;
    const m = useMessages();
    if (!c) return null;
    return (
        <Menu>
            <MenuTrigger
                aria-label={m.changeCurrency(c.currency)}
                className={cx(
                    'group/currency hover:bg-tint/[0.07] -ms-1 flex shrink-0 items-center gap-0.5 rounded-md px-1 py-0.5 text-sm outline-hidden focus-ring',
                    c.foreign ? 'text-primary' : 'text-muted-foreground',
                    className,
                )}
            >
                {c.foreign ? c.currency : money.symbol}
                <FieldChevron className="text-inherit duration-150 group-data-popup-open/currency:rotate-180" />
            </MenuTrigger>
            <MenuContent align="start" offset={8} aria-label={m.currency} className="max-h-72 w-60 overflow-y-auto">
                <MenuItem onSelect={() => c.pick(c.home)} className="gap-2 py-1.5">
                    <span className="w-9 font-medium">{c.home}</span>
                    <span className="text-muted-foreground">{m.yourCurrency}</span>
                </MenuItem>
                <MenuSeparator />
                <div className="text-muted-foreground px-3 pt-1 pb-1.5 text-xs">{m.otherCurrencies}</div>
                {c.choices.map((code) => (
                    <MenuItem key={code} onSelect={() => c.pick(code)} className="gap-2 py-1.5">
                        <span className="w-9 font-medium">{code}</span>
                        <span className="text-muted-foreground">{currencySymbol(code, 'en')}</span>
                    </MenuItem>
                ))}
            </MenuContent>
        </Menu>
    );
}

/**
 * The line under a converting field: getting the rate, the rate and what the
 * typed amount comes to, or what the last amount was converted from.
 */
export function MoneyConversionHint({ money, className }: { money: MoneyInputState; className?: string }) {
    const c = money.conversion;
    const m = useMessages();
    if (!c || (!c.foreign && !c.converted)) return null;
    const { home, locale } = c;
    const row = cx('text-muted-foreground flex items-center gap-1.5 text-xs', className);
    if (!c.foreign) {
        const from = c.converted!;
        return (
            <p id={money.hintId} role="status" className={row}>
                <InfoIcon className="text-primary shrink-0" />
                {m.convertedFrom(formatMoney(from.amount, from.currency, locale), roundRate(from.rate))}
            </p>
        );
    }
    return (
        <p id={money.hintId} role="status" className={row}>
            {c.status === 'idle' || c.status === 'loading' ? (
                <>
                    <Spinner className="size-3" /> {m.gettingRate}
                </>
            ) : c.rate === null ? (
                <>
                    <AlertIcon className="text-destructive shrink-0" /> {m.ratesUnavailable(home)}
                </>
            ) : (
                <>
                    <InfoIcon className="text-primary shrink-0" />
                    <span>
                        {c.preview !== null && (
                            <span className="text-foreground font-medium">
                                ≈ {formatMoney(c.preview, home, locale)} ·{' '}
                            </span>
                        )}
                        {m.rateOf(c.currency, formatMoney(Math.round(c.rate * 10 ** minorDigits(home)), home, locale))}{' '}
                        ({c.source ? `${c.source}, ` : ''}
                        {formatDate(c.date!, locale, 'day')})
                    </span>
                </>
            )}
        </p>
    );
}

/**
 * MoneyInput's behaviour without its markup: spread `inputProps` onto any
 * input (e.g. an InputGroupInput next to your own addons) and show `error`.
 * With `convert`, `conversion` drives MoneyCurrencyMenu and MoneyConversionHint.
 */
export function useMoneyInput({
    value: valueProp,
    defaultValue = null,
    onValueChange,
    onValueCommit,
    currency: currencyProp,
    locale: localeProp,
    allowNegative = false,
    allowEmpty = false,
    onCancel,
    convert,
}: MoneyInputOptions) {
    const locale = useLocale(localeProp);
    const currency = currencyCode(currencyProp, 'MoneyInput');
    const m = useMessages();
    const [value, onChange, resetValue] = useControllable(valueProp, defaultValue, onValueChange);
    const initial = convert?.initial ?? null;
    // The currency being typed in: `currency`, or a foreign one converted into it.
    const [inputCurrency, setInputCurrency] = useState(() => initial?.currency ?? currency);
    const foreign = !!convert && inputCurrency !== currency;
    const rates = useRates(convert?.loadRates, foreign);

    const format = (v: Money | null) => (v === null ? '' : formatAmount(v, currency, locale));
    // Text that isn't the value written in `currency` (typed, or a saved foreign amount), and what
    // it reads as in the currency typed in, read once as it's typed. Null shows the value.
    const [draft, setDraft] = useState<Draft | null>(() =>
        initial ? { text: formatAmount(initial.amount, initial.currency, locale), amount: initial.amount } : null,
    );
    // While an edit is under way: what it started from, which Escape goes back to.
    const [before, setBefore] = useState<{ value: Money | null; converted: ForeignAmount | null } | null>(null);
    const [error, setError] = useState<string | null>(null);
    // What the shown amount was last converted from.
    const [converted, setConverted] = useState<ForeignAmount | null>(null);
    const errorId = useId();
    const hintId = useId();
    const text = draft?.text ?? format(value);

    const rateFor = (from: string) => {
        if (!rates.table) return null;
        try {
            return rateBetween(rates.table, from, currency);
        } catch {
            return null;
        }
    };
    const rate = foreign ? rateFor(inputCurrency) : null;

    /** What `t` means in `cur`: an amount, null when empty, or undefined when it isn't one. */
    const read = (t: string, cur: string): Money | null | undefined => {
        const trimmed = t.trim();
        if (trimmed === '') return null;
        try {
            return parseMoneyInput(trimmed, cur, locale);
        } catch {
            return undefined;
        }
    };

    /** Why `amount`, typed in `cur`, can't be the value; null when it can. */
    const problem = (amount: Money | null | undefined, cur: string) =>
        amount === undefined
            ? m.notAnAmount(formatAmount(3274000, cur, locale), locale.endsWith('-IN') ? '1.5L' : '10k')
            : amount === null
              ? allowEmpty
                  ? null
                  : m.enterAmount
              : amount < 0 && !allowNegative
                ? m.noNegative
                : null;

    /** Reports what's typed: the amount in `currency` (converted at `r`), or null while it isn't one. */
    function report(amount: Money | null | undefined, cur: string, r: number | null) {
        if (amount === null || amount === undefined || problem(amount, cur)) {
            onChange(null);
            if (amount === null) convert?.onForeign?.(null);
        } else if (cur === currency) {
            onChange(amount);
            convert?.onForeign?.(null);
        } else if (r === null) {
            onChange(null); // the rate isn't here yet: never report an unconverted amount
        } else {
            onChange(convertMinor(amount, r, cur, currency));
            convert?.onForeign?.({ currency: cur, amount, rate: r, date: rates.table!.date });
        }
    }

    /** Text the person changed: an edit starts, if it hadn't. */
    function edit(next: Draft, cur: string, r: number | null) {
        if (!before) setBefore({ value, converted });
        setDraft(next);
        setConverted(null);
        report(next.amount, cur, r);
    }

    // Once the rates arrive, report the conversion of what's already typed.
    const ratesArrived = useEffectEvent(() => {
        if (before && foreign && draft) report(draft.amount, inputCurrency, rate);
    });
    useEffect(() => {
        if (rates.table) ratesArrived();
    }, [rates.table]);

    /** Ends an edit (blur, Enter): checks what's typed, shows it tidied, and commits it. Returns whether it could. */
    function commit(): boolean {
        if (!before) return true;
        const amount = draft ? draft.amount : value;
        const why = problem(amount, inputCurrency);
        if (amount === undefined || why !== null) {
            setError(why);
            return false;
        }
        if (amount !== null && foreign) {
            if (rate === null) {
                setError(rates.status === 'error' ? m.rateFailed : m.rateLoading);
                return false;
            }
            const home = convertMinor(amount, rate, inputCurrency, currency);
            setConverted({ currency: inputCurrency, amount, rate, date: rates.table!.date });
            setInputCurrency(currency);
            finish();
            onValueCommit?.(home);
            return true;
        }
        finish();
        onValueCommit?.(amount);
        return true;
    }

    function finish() {
        setError(null);
        setDraft(null);
        setBefore(null);
    }

    /** Switches the currency being typed in. */
    function pick(cur: string) {
        setInputCurrency(cur);
        setError(null);
        // What's there is now read in that currency; a new one's rate is reported when it arrives.
        if (text.trim()) edit({ text, amount: read(text, cur) }, cur, cur === currency ? null : rateFor(cur));
    }

    const preview =
        foreign && rate !== null && draft?.amount != null
            ? convertMinor(draft.amount, rate, inputCurrency, currency)
            : null;

    const reset = () => {
        resetValue();
        setInputCurrency(initial?.currency ?? currency);
        setDraft(
            initial ? { text: formatAmount(initial.amount, initial.currency, locale), amount: initial.amount } : null,
        );
        setBefore(null);
        setError(null);
        setConverted(null);
    };

    const hinted = foreign || !!converted;
    const inputProps = {
        type: 'text',
        inputMode: 'decimal',
        autoComplete: 'off',
        spellCheck: false,
        value: text,
        'aria-invalid': error ? true : undefined,
        'aria-describedby': cx(error ? errorId : hinted && hintId) || undefined,
        onChange: (e: ChangeEvent<HTMLInputElement>) =>
            edit({ text: e.target.value, amount: read(e.target.value, inputCurrency) }, inputCurrency, rate),
        onBlur: () => {
            commit();
        },
        onKeyDown: (e: KeyboardEvent<HTMLInputElement>) => {
            if (e.key === 'Enter') {
                e.preventDefault();
                commit();
            } else if (e.key === 'Escape') {
                e.preventDefault();
                setInputCurrency(currency);
                if (before) {
                    onChange(before.value);
                    convert?.onForeign?.(before.converted);
                    setConverted(before.converted);
                }
                finish();
                onCancel?.();
            }
        },
    } as const;

    return {
        inputProps,
        /** The amount in minor units, or null. */
        value,
        /** Back to the first amount (on a form's reset). */
        reset,
        /** The symbol of the currency being typed in, in this locale, e.g. "₹" or "$". */
        symbol: currencySymbol(inputCurrency, locale),
        error,
        errorId,
        /** Id of MoneyConversionHint's line, which the input is described by. */
        hintId,
        text,
        commit,
        /** The value formatted with its symbol, e.g. "₹1,52,000.00". */
        formatted: value === null ? '' : formatMoney(value, currency, locale),
        /** With `convert`: the currency switch and conversion state; null without. */
        conversion: convert
            ? {
                  /** The field's own currency. */
                  home: currency,
                  locale,
                  /** The currency being typed in. */
                  currency: inputCurrency,
                  /** Whether that's another currency, converted into `home`. */
                  foreign,
                  /** Other currencies to offer: `convert.currencies`, less those the loaded rates lack. */
                  choices: convert.currencies.filter(
                      (c) => c !== currency && (!rates.table || c === rates.table.base || c in rates.table.rates),
                  ),
                  pick,
                  status: rates.status,
                  /** Units of `home` per 1 of `currency`, once loaded. */
                  rate,
                  /** Day of the rates, "YYYY-MM-DD", once loaded. */
                  date: rates.table?.date ?? null,
                  source: convert.source,
                  /** What the typed amount comes to in `home`. */
                  preview,
                  /** What the shown amount was converted from, after a conversion. */
                  converted,
              }
            : null,
    };
}

/** Text typed in the field, and what it reads as: an amount, null when empty, or undefined when it isn't one. */
interface Draft {
    text: string;
    amount: Money | null | undefined;
}

export type MoneyInputState = ReturnType<typeof useMoneyInput>;

type RatesStatus = 'idle' | 'loading' | 'ready' | 'error';

/** Loads rates the first time they're needed (and again after a failure, when next needed). */
function useRates(load: CurrencyConversion['loadRates'] | undefined, needed: boolean) {
    const [state, setState] = useState<{ table: RateTable | null; status: RatesStatus }>({
        table: null,
        status: 'idle',
    });
    const start = useEffectEvent(() => {
        if (!load || state.status === 'ready' || state.status === 'loading') return;
        // What came back is checked: it's often a fetched response.
        const done = (table: unknown) =>
            setState(
                isRateTable(table)
                    ? { table: { ...table, date: toDate(table.date) }, status: 'ready' }
                    : { table: null, status: 'error' },
            );
        let result: ReturnType<typeof load>;
        try {
            result = load();
        } catch {
            return done(null);
        }
        if (result && typeof (result as Promise<unknown>).then === 'function') {
            setState({ table: null, status: 'loading' });
            (result as Promise<unknown>).then(done, () => done(null));
        } else done(result);
    });
    useEffect(() => {
        // Starting a load is this effect's job (it follows `needed`); its 'loading' is set as it starts.
        // oxlint-disable-next-line react/set-state-in-effect
        if (needed) start();
    }, [needed]);
    return state;
}

const roundRate = (r: number) => (r >= 100 ? r.toFixed(2) : r >= 1 ? r.toFixed(4) : r.toPrecision(4));

/** Typing amounts in other currencies, converted into the field's own. */
export interface CurrencyConversion {
    /** Currencies to offer besides the field's own, in order. Those the loaded rates lack are left out. */
    currencies: readonly string[];
    /**
     * Gets the rates, the first time another currency is picked. Return them
     * (from a cache) or a promise; null when unavailable. Cache as you see fit.
     */
    loadRates: () => RateTable | null | Promise<RateTable | null>;
    /** Named with the rate, e.g. "ECB". */
    source?: string;
    /** The original after a conversion, or null when the amount was typed in the field's currency. */
    onForeign?: (original: ForeignAmount | null) => void;
    /** Open showing a saved foreign amount (e.g. editing an entry that was converted). */
    initial?: ForeignAmount | null;
}

export interface MoneyInputOptions {
    /** Amount in minor units (paise, cents), or null when empty, when you keep it. */
    value?: Money | null;
    /** The first amount, when the field keeps its own. */
    defaultValue?: Money | null;
    /**
     * Every change, as it's typed: the amount (converted, when typed in another currency), or null
     * while the text isn't one, so a Save button never misses it.
     */
    onValueChange?: (value: Money | null) => void;
    /** Each finished edit, on blur or Enter, once what's typed is an amount (converted, when foreign). */
    onValueCommit?: (value: Money | null) => void;
    /** ISO 4217 code, e.g. "INR", "USD" (any case). */
    currency: string;
    /** Decides digit grouping and the symbol, e.g. "en-IN" (1,52,000) or "en-US" (152,000). Defaults to the LocaleProvider's. */
    locale?: string;
    allowNegative?: boolean;
    allowEmpty?: boolean;
    /** Called on Escape, after going back to the amount from before the edit. */
    onCancel?: () => void;
    /** Let people type in another currency, converted at the rates you load. */
    convert?: CurrencyConversion;
}

/**
 * Also takes the input's own props (placeholder, aria-*, onBlur…), except
 * the value and its typing, which MoneyInput runs. className goes on the wrapper.
 * With `name`, the amount in minor units (e.g. "15200000") is submitted with a form.
 */
export interface MoneyInputProps
    extends
        MoneyInputOptions,
        Omit<
            ComponentProps<'input'>,
            keyof MoneyInputOptions | 'defaultValue' | 'size' | 'type' | 'inputMode' | 'children'
        > {
    /** Replaces the currency symbol (or the currency switch), e.g. with your own. */
    start?: ReactNode;
    /** Content after the input, e.g. a unit or a clear button. */
    end?: ReactNode;
    /** Height, matching Button's: sm (32px), default (40px) or lg (44px). */
    size?: FieldSize;
    /** Smaller still and right-aligned, for editing inside table rows. */
    compact?: boolean;
}
