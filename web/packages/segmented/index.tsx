import { useFieldGroupProps } from '@zen/field';
import { cx } from '@zen/utils/cx';
import { indicatorProps, useIndicator } from '@zen/utils/indicator';
import { useControllable } from '@zen/utils/useControllable';
import { ComponentProps, createContext, ReactNode, useContext, useId, useRef } from 'react';

interface SegmentedContextValue {
    name: string;
    value: string | null;
    select: (value: string) => void;
    disabled: boolean;
    /** Whether the sliding indicator is measured (until then, the checked option has its own background). */
    measured: boolean;
}

const SegmentedContext = createContext<SegmentedContextValue | null>(null);

/**
 * A small set of mutually exclusive options, shown as a pill row. Native radio
 * inputs underneath, so arrow keys and forms work as for any radio group. The
 * selection slides between options, like Pills. Fill it with
 * SegmentedItem (any content: text, icons, a disabled option).
 */
export default function Segmented<V extends string>({
    label,
    value: valueProp,
    defaultValue = null,
    onValueChange,
    name,
    disabled = false,
    className,
    children,
    ...rest
}: SegmentedProps<V>) {
    const [value, setValue] = useControllable<V | null, V>(valueProp, defaultValue, onValueChange);
    const id = useId();
    const trackRef = useRef<HTMLDivElement>(null);
    // Where the checked option is, for the sliding indicator (null until measured:
    // before then, e.g. in server HTML, the checked option has its own background).
    // A radio's checked state isn't an attribute, so the value is a dependency.
    const box = useIndicator(trackRef, 'label:has(input:checked)', value);
    const field = useFieldGroupProps(rest);

    return (
        <div className={cx('zen__segmented flex flex-col gap-2', className)}>
            {label && (
                <span id={id} className="text-sm font-medium">
                    {label}
                </span>
            )}
            <div
                ref={trackRef}
                role="radiogroup"
                aria-disabled={disabled || undefined}
                {...rest}
                {...field}
                aria-labelledby={label ? id : (field['aria-labelledby'] ?? rest['aria-labelledby'])}
                className="glow-edge border-tint/10 bg-tint/[0.03] relative inline-flex w-fit flex-wrap gap-1 rounded-xl border p-1"
            >
                {box && (
                    <span
                        aria-hidden
                        className="zen__segmented-indicator zen__indicator bg-primary/15 rounded-lg shadow-[inset_0_0_0_1px_oklch(var(--primary)/0.4)]"
                        {...indicatorProps(box)}
                    />
                )}
                <SegmentedContext.Provider
                    value={{
                        name: name ?? id,
                        value,
                        select: setValue as (value: string) => void,
                        disabled,
                        measured: box !== null,
                    }}
                >
                    {children}
                </SegmentedContext.Provider>
            </div>
        </div>
    );
}

/** One option of a Segmented: a native radio covering whatever you put inside. */
export function SegmentedItem({ value, disabled, className, children }: SegmentedItemProps) {
    const group = useContext(SegmentedContext);
    if (!group) throw new Error('SegmentedItem must be inside a Segmented');
    return (
        <label
            className={cx(
                'text-muted-foreground relative inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm transition-[color,background-color,box-shadow,scale] duration-300 not-has-disabled:active:scale-[0.97]',
                'hover:text-foreground has-checked:text-foreground has-focus-ring',
                'has-disabled:hover:text-muted-foreground has-disabled:cursor-not-allowed has-disabled:opacity-50',
                !group.measured &&
                    'has-checked:bg-primary/15 has-checked:shadow-[inset_0_0_0_1px_oklch(var(--primary)/0.4)]',
                className,
            )}
        >
            <input
                type="radio"
                // The real radio covers its option, invisible: it's what gets clicked,
                // tapped and focused, so the pointer and assistive tech hit the same element.
                className="absolute inset-0 z-10 m-0 size-full cursor-pointer appearance-none rounded-[inherit] opacity-0 disabled:cursor-not-allowed"
                name={group.name}
                value={value}
                checked={group.value === value}
                disabled={disabled || group.disabled}
                onChange={() => group.select(value)}
            />
            {children}
        </label>
    );
}

export interface SegmentedProps<V extends string> extends Omit<ComponentProps<'div'>, 'defaultValue' | 'children'> {
    /** Shown above the options, naming the group. Without it, give the group an aria-label or aria-labelledby. */
    label?: ReactNode;
    /** The chosen option when you keep it, or null for none yet. */
    value?: V | null;
    /** The first chosen option, when the control keeps its own. */
    defaultValue?: V | null;
    onValueChange?: (value: V) => void;
    /** Form field name; defaults to a generated one. */
    name?: string;
    /** Every option off. */
    disabled?: boolean;
    className?: string;
    /** The SegmentedItems. */
    children: ReactNode;
}

export interface SegmentedItemProps {
    value: string;
    /** Skipped by the arrow keys and can't be chosen. */
    disabled?: boolean;
    className?: string;
    /** What the option shows: text, an icon, both. */
    children: ReactNode;
}
