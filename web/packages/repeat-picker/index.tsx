import { useLocale, useMessages } from '@zen/locale-provider';
import Chip from '@zen/chip';
import Input from '@zen/input';
import Select, { SelectItem } from '@zen/select';
import { cx } from '@zen/utils/cx';
import { FormValue } from '@zen/utils/form-value';
import { useControllable } from '@zen/utils/useControllable';
import {
    type DateString,
    dayOfWeek,
    formatDate,
    parseDate,
    weekdayNames,
    weekdayOrder,
    weekStart,
} from '@zen/utils/date';
import { describeRepeat, nextOccurrences, type Repeat } from '@zen/utils/repeat';
import { ComponentProps, useState } from 'react';
import { toAsciiDigits } from '@zen/utils/numerals';

const UNITS = ['day', 'week', 'month', 'year'] as const;

/**
 * How often something recurs, e.g. a bill: every n days, weeks, months or
 * years, on chosen weekdays or a day of the month. Says what it means in
 * words, and with a `start` date, the next few dates it falls on.
 */
export default function RepeatPicker({
    value: valueProp,
    defaultValue = { every: 1, unit: 'month' },
    onValueChange,
    locale: localeProp,
    start: startProp,
    weekStartsOn: weekStartsOnProp,
    label: labelProp,
    name,
    className,
    ...rest
}: RepeatPickerProps) {
    const m = useMessages();
    const label = labelProp ?? m.repeats;
    const locale = useLocale(localeProp);
    const start = parseDate(startProp) ?? undefined;
    const weekStartsOn = weekStartsOnProp ?? weekStart(locale);
    const [value, onChange, reset] = useControllable(valueProp, defaultValue, onValueChange);
    // A weekly rule counts its weeks from the first day the chips show, unless it names its own.
    const rule = value.unit === 'week' ? { ...value, weekStartsOn: value.weekStartsOn ?? weekStartsOn } : value;
    const [count, setCount] = useState(String(value.every));
    if (Number(count) !== value.every && count !== '') setCount(String(value.every));
    const names = weekdayNames(locale);
    const days = weekdayOrder(weekStartsOn);
    const weekdays = value.weekdays ?? (start ? [dayOfWeek(start)] : []);
    const plural = value.every !== 1;

    const setUnit = (unit: Repeat['unit']) => {
        const next: Repeat = { every: value.every, unit };
        if (unit === 'week') {
            next.weekStartsOn = weekStartsOn;
            if (start) next.weekdays = [dayOfWeek(start)];
        }
        if (unit === 'month') next.day = start ? Number(start.slice(8)) : 1;
        onChange(next);
    };

    return (
        <fieldset className={cx('zen__repeat-picker flex flex-col gap-3', className)} {...rest}>
            <FormValue name={name} value={JSON.stringify(rule)} onReset={reset} />
            <legend className="sr-only">{label}</legend>
            <div className="flex items-center gap-2 text-sm">
                <span className="text-muted-foreground">{m.every}</span>
                <Input
                    aria-label={m.howMany}
                    inputMode="numeric"
                    value={count}
                    onChange={(e) => {
                        const text = toAsciiDigits(e.target.value).replace(/\D/g, '').slice(0, 3);
                        setCount(text);
                        if (Number(text) >= 1) onChange({ ...value, every: Number(text) });
                    }}
                    onBlur={() => setCount(String(value.every))}
                    className="w-16 text-center tabular-nums"
                />
                <Select aria-label={m.unit} value={value.unit} onValueChange={setUnit} className="w-32">
                    {UNITS.map((u) => (
                        <SelectItem key={u} value={u}>
                            {m.repeatUnit(u, plural ? 2 : 1)}
                        </SelectItem>
                    ))}
                </Select>
            </div>
            {value.unit === 'week' && (
                <div role="group" aria-label={m.on} className="flex flex-wrap gap-1.5">
                    {days.map((d) => {
                        const on = weekdays.includes(d);
                        return (
                            <Chip
                                key={d}
                                pressed={on}
                                // At least one day.
                                onClick={() => {
                                    if (on && weekdays.length === 1) return;
                                    onChange({
                                        ...rule,
                                        weekdays: on ? weekdays.filter((w) => w !== d) : [...weekdays, d],
                                    });
                                }}
                            >
                                {names[d]}
                            </Chip>
                        );
                    })}
                </div>
            )}
            {value.unit === 'month' && (
                <Select
                    aria-label={m.on}
                    value={String(value.day ?? (start ? Number(start.slice(8)) : 1))}
                    onValueChange={(d) => onChange({ ...value, day: Number(d) })}
                    className="w-40"
                >
                    {Array.from({ length: 31 }, (_, i) => (
                        <SelectItem key={i + 1} value={String(i + 1)}>
                            {m.day(i + 1)}
                        </SelectItem>
                    ))}
                    <SelectItem value="-1">{m.lastDay}</SelectItem>
                </Select>
            )}
            <p aria-live="polite" className="text-muted-foreground text-sm">
                {describeRepeat(rule, locale, start, m)}
                {start && (
                    <>
                        <br />
                        {m.next}{' '}
                        {nextOccurrences(rule, start, 3)
                            .map((d) => formatDate(d, locale))
                            .join(', ')}
                    </>
                )}
            </p>
        </fieldset>
    );
}

/** Other props (aria-*, data-*, an id) go on the fieldset. */
export interface RepeatPickerProps extends Omit<ComponentProps<'fieldset'>, 'defaultValue' | 'children'> {
    /** The rule, when you keep it. */
    value?: Repeat;
    /** The first rule, when the picker keeps its own. Every month by default. */
    defaultValue?: Repeat;
    onValueChange?: (value: Repeat) => void;
    /** Form field name: the rule is submitted as JSON. */
    name?: string;
    /** For weekday and date names, and the week's first day. Defaults to the LocaleProvider's. */
    locale?: string;
    /** When it starts: its weekday and day of the month are the defaults, and the next dates are shown. */
    start?: DateString;
    /** The week's first day, 0 for Sunday … 6: the chips' order, and the rule's `weekStartsOn`. Defaults to the locale's. */
    weekStartsOn?: number;
    /** The group's name for screen readers (default "Repeats"). */
    label?: string;
    className?: string;
}
