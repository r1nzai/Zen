import { useLocale, useMessages } from '@zen/locale-provider';
import Badge from '@zen/badge';
import Button from '@zen/button';
import Collapse from '@zen/collapse';
import { useField } from '@zen/field';
import Search from '@zen/icons/search';
import XMark from '@zen/icons/x-mark';
import { InputGroupAddon, InputGroupInput } from '@zen/input-group';
import { cx } from '@zen/utils/cx';
import { fold } from '@zen/utils/fold';
import { FormValue } from '@zen/utils/form-value';
import { useControllable } from '@zen/utils/useControllable';
import { FieldChevron } from '@zen/utils/field-chevron';
import { CheckIcon } from '@zen/utils/status-icons';
import { FIELD_SIZE, type FieldSize, PLACEHOLDER, POPUP, TRIGGER, TRIGGER_OPEN } from '@zen/utils/styles';
import { anchoredStyle, useAnchoredPopup } from '@zen/utils/useAnchoredPopup';
import { useVirtualList } from '@zen/utils/useVirtualList';
import {
    ChangeEvent,
    ComponentProps,
    createContext,
    KeyboardEvent,
    ReactNode,
    RefObject,
    useContext,
    useEffect,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
} from 'react';

interface ComboboxContextValue<T = unknown> {
    multiple: boolean;
    required: boolean;
    keyOf: (item: T) => string;
    textOf: (item: T) => string;
    /** All items, and those matching the search. */
    items: readonly T[];
    /** Chosen items that may not be in `items` (for showing the value). */
    selectedItems: readonly T[];
    matches: readonly T[];
    /** Chosen keys, in the order they were chosen. */
    chosen: readonly string[];
    toggle: (key: string) => void;
    query: string;
    setQuery: (query: string) => void;
    /** The item the keyboard (or pointer) is on. */
    active: string | null;
    setActive: (key: string | null) => void;
    createRef: RefObject<((text: string) => void) | null>;
    popup: ReturnType<typeof useAnchoredPopup<HTMLDivElement>>;
    triggerRef: RefObject<HTMLDivElement | null>;
    listRef: RefObject<HTMLUListElement | null>;
    optionId: (key: string) => string;
    itemHeightRef: RefObject<number>;
    /** What names the list: whatever names the field (ComboboxTrigger says). */
    listLabelledBy: string | undefined;
    setListLabelledBy: (ids: string | undefined) => void;
}

const ComboboxContext = createContext<ComboboxContextValue | null>(null);
const useCombobox = <T,>() => {
    const context = useContext(ComboboxContext);
    if (!context) throw new Error('Combobox parts must be inside a Combobox');
    return context as ComboboxContextValue<T>;
};

/**
 * Pick one or several items from a list you can search: a field that opens a
 * panel with a search box and the matching items. Compose it from
 * ComboboxTrigger, ComboboxPopup, ComboboxSearch, ComboboxList (virtualized,
 * for long lists), ComboboxItem, ComboboxEmpty and ComboboxCreate. Keyboard:
 * Enter, Space or ↓ on the field opens it, typing searches, ↑↓ move, Enter
 * chooses, Escape closes. Strings (and numbers) and `{ key, text }` items read
 * themselves; any other shape says how to read a key and text from one with
 * `itemKey` and `itemText`.
 */
export default function Combobox<T>(props: ComboboxProps<T>) {
    const locale = useLocale();
    const {
        items,
        itemKey = (item: T) => (typeof item === 'object' ? (item as { key: string }).key : String(item)),
        itemText = (item: T) => (typeof item === 'object' ? (item as { text: string }).text : String(item)),
        filter = (item: T, query: string) => fold(itemText(item), locale).includes(fold(query, locale)),
        selectedItems = [],
        name,
        required = false,
        children,
    } = props;
    const multiple = props.multiple === true;
    const [value, setValue, reset] = useControllable<string | null | readonly string[]>(
        props.value,
        props.defaultValue ?? (multiple ? [] : null),
        props.onValueChange as ((value: string | null | readonly string[]) => void) | undefined,
    );
    const chosen = typeof value === 'string' ? [value] : (value ?? []);

    const [query, setOwnQuery] = useState('');
    const setQuery = (next: string) => {
        if (next === query) return;
        setOwnQuery(next);
        props.onQueryChange?.(next);
    };
    const [active, setActive] = useState<string | null>(null);
    const [listLabelledBy, setListLabelledBy] = useState<string>();
    const createRef = useRef<((text: string) => void) | null>(null);
    const triggerRef = useRef<HTMLDivElement>(null);
    const listRef = useRef<HTMLUListElement>(null);
    const itemHeightRef = useRef(35);
    const matches = useMemo(
        () => (query ? items.filter((item) => filter(item, query)) : items),
        [items, query, filter],
    );

    const popup = useAnchoredPopup<HTMLDivElement>({
        onOpenChange: (open) => {
            if (open) return;
            // Each opening starts fresh: the whole list, nothing highlighted.
            setActive(null);
            setQuery('');
            // Closed while focus was inside (Escape, choosing): back to the field.
            if (popup.popupRef.current?.contains(document.activeElement)) triggerRef.current?.focus();
        },
    });

    const toggle = (key: string) => {
        if (multiple) {
            const has = chosen.includes(key);
            setValue(has ? chosen.filter((k) => k !== key) : [...chosen, key]);
        } else {
            setValue(key);
            popup.setOpen(false);
        }
    };

    const context: ComboboxContextValue<T> = {
        multiple,
        keyOf: itemKey,
        textOf: itemText,
        items,
        selectedItems,
        matches,
        chosen,
        toggle,
        query,
        setQuery,
        active,
        setActive,
        createRef,
        popup,
        triggerRef,
        listRef,
        optionId: (key) => `${popup.id}-option-${key}`,
        itemHeightRef,
        listLabelledBy,
        setListLabelledBy,
        required,
    };
    return (
        <ComboboxContext.Provider value={context as ComboboxContextValue}>
            {children}
            <FormValue
                name={name}
                value={multiple ? chosen : (chosen[0] ?? '')}
                onReset={reset}
                required={required}
                anchor={popup.id}
            />
        </ComboboxContext.Provider>
    );
}

/**
 * The field: shows the choice (text, or chips when `multiple`) or the
 * placeholder, and opens the panel. Pass children to show the value your own way.
 */
export function ComboboxTrigger({
    placeholder: placeholderProp,
    disabled,
    size = 'default',
    className,
    style,
    children,
    ...rest
}: ComboboxTriggerProps) {
    const m = useMessages();
    const placeholder = placeholderProp ?? m.selectPlaceholder;
    const box = useCombobox();
    const { popup, required, triggerRef } = box;
    // Inside a Field: its id, label (a div can't be a <label>'s target), hint and error.
    const field = useField();
    const id = rest.id ?? field?.id ?? `${popup.id}-field`;
    // The list is named like the field: by the same labels, or by the field when it has an aria-label
    // (a name isn't followed through two aria-labelledby hops).
    const labelledBy = rest['aria-labelledby'] ?? (rest['aria-label'] ? id : field?.labelId);
    const { setListLabelledBy } = box;
    useEffect(() => setListLabelledBy(labelledBy), [labelledBy, setListLabelledBy]);
    // Whether the panel was open when this press began (a press on the field closes an
    // open panel before the click arrives, so the click mustn't reopen it).
    const wasOpen = useRef(false);
    const open = () => !disabled && popup.setOpen(true);

    return (
        <div
            id={id}
            aria-labelledby={rest['aria-label'] ? undefined : field?.labelId}
            aria-invalid={field?.['aria-invalid']}
            {...rest}
            aria-describedby={cx(field?.['aria-describedby'], rest['aria-describedby']).trim() || undefined}
            ref={triggerRef}
            role="combobox"
            tabIndex={disabled ? -1 : 0}
            aria-haspopup="listbox"
            aria-expanded={popup.open}
            aria-controls={popup.id}
            aria-disabled={disabled || undefined}
            aria-required={required || undefined}
            data-popup-open={popup.triggerProps['data-popup-open']}
            data-zen-anchor={popup.triggerProps['data-zen-anchor']}
            style={{ ...popup.triggerProps.style, ...style }}
            onPointerDown={(e) => {
                rest.onPointerDown?.(e);
                wasOpen.current = popup.open;
            }}
            onClick={(e) => {
                rest.onClick?.(e);
                // Inside a <label>, the click would also go to the list's search input and close the list.
                e.preventDefault();
                if (wasOpen.current) popup.setOpen(false);
                else open();
                wasOpen.current = false;
            }}
            onKeyDown={(e) => {
                rest.onKeyDown?.(e);
                // A chip's × has its own Enter and Space.
                if (e.target === e.currentTarget && ['Enter', ' ', 'ArrowDown'].includes(e.key)) {
                    e.preventDefault();
                    open();
                }
            }}
            className={cx(
                TRIGGER,
                FIELD_SIZE[size],
                // A set width that doesn't shrink in a crowded row (className can change both).
                'w-56 shrink-0',
                disabled ? 'cursor-not-allowed opacity-50' : 'cursor-pointer',
                popup.open && TRIGGER_OPEN,
                className,
            )}
        >
            <div
                className={cx(
                    // Takes all the space beside the chevron, whatever its content.
                    'flex min-w-0 flex-1 items-center gap-1 overflow-hidden text-sm',
                    disabled ? 'text-muted-foreground' : 'text-foreground',
                )}
            >
                {children ?? <ComboboxValue placeholder={placeholder} />}
            </div>
            <FieldChevron open={popup.open} />
        </div>
    );
}

/** The default value display: the chosen item's text, or removable chips when `multiple`. */
function ComboboxValue({ placeholder }: { placeholder: string }) {
    const box = useCombobox();
    const m = useMessages();
    const byKey = new Map([...box.selectedItems, ...box.items].map((item) => [box.keyOf(item), item]));
    // Chosen items with text to show (an item without text, e.g. an empty "nothing chosen" item, shows the placeholder).
    const chosen = box.chosen.flatMap((key) => {
        const text = byKey.has(key) ? box.textOf(byKey.get(key)) : undefined;
        return text ? [{ key, text }] : [];
    });
    if (!chosen.length) return <span className={PLACEHOLDER}>{placeholder}</span>;
    if (!box.multiple) return <>{chosen[0].text}</>;
    return (
        <Collapse
            items={chosen}
            itemKey={(chip) => chip.key}
            badgeVariant="secondary"
            badgeClassName="h-6 min-w-min gap-2"
            className="w-full gap-1"
        >
            {(chip) => (
                <Badge className="flex h-6 min-w-min gap-2 pe-1" variant="secondary">
                    {chip.text}
                    <Button
                        aria-label={m.remove(chip.text)}
                        onClick={(e) => {
                            // Removing a chip doesn't open the list.
                            e.stopPropagation();
                            box.toggle(chip.key);
                            // The × goes with its chip.
                            box.triggerRef.current?.focus();
                        }}
                        variant="ghost"
                        size="icon"
                        // Up 1px: capitals sit above their line box's centre, so this centres the × on them.
                        className="group/remove relative -top-px size-4 rounded-sm p-0.5"
                    >
                        <XMark className="zen__combobox-remove-icon size-3 transition duration-300 group-hover/remove:rotate-90" />
                    </Button>
                </Badge>
            )}
        </Collapse>
    );
}

/** The panel under the field. Put ComboboxSearch and ComboboxList in it. */
export function ComboboxPopup({ className, children }: { className?: string; children: ReactNode }) {
    const { popup } = useCombobox();
    return (
        <div
            {...popup.popupProps}
            style={anchoredStyle(popup.id, { offset: 5, width: 'match' })}
            className={cx('zen__popover', POPUP, 'overflow-visible p-0', className)}
        >
            <div className="divide-tint/10 flex w-full flex-col divide-y overflow-hidden rounded-xl">{children}</div>
        </div>
    );
}

/** The search box: focused when the panel opens; ↑↓ move through the matches and Enter chooses. */
export function ComboboxSearch({ placeholder, 'aria-label': ariaLabel }: ComboboxSearchProps) {
    const box = useCombobox();
    const m = useMessages();
    const input = useRef<HTMLInputElement>(null);
    useEffect(() => {
        if (box.popup.open) input.current?.focus();
    }, [box.popup.open]);

    const keys = box.matches.map(box.keyOf);
    const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
        const i = box.active === null ? -1 : keys.indexOf(box.active);
        const go = (to: number) => {
            e.preventDefault();
            if (!keys.length) return;
            const next = keys[(to + keys.length) % keys.length];
            box.setActive(next);
            scrollIntoView(box.listRef.current, keys.indexOf(next), box.itemHeightRef.current);
        };
        if (e.key === 'ArrowDown') go(i + 1);
        else if (e.key === 'ArrowUp') go(i === -1 ? keys.length - 1 : i - 1);
        else if (e.key === 'Enter') {
            e.preventDefault();
            if (box.active !== null) box.toggle(box.active);
            else if (!keys.length && box.query && box.createRef.current) {
                box.createRef.current(box.query);
                box.setQuery('');
            }
        }
    };

    return (
        // InputGroup's parts, without the field shell (the panel is the surface).
        <div className="flex h-10 grow items-center gap-2 px-3">
            <InputGroupAddon>
                <Search />
            </InputGroupAddon>
            <InputGroupInput
                ref={input}
                placeholder={placeholder ?? m.search}
                aria-label={ariaLabel ?? m.searchOptions}
                aria-controls={`${box.popup.id}-list`}
                aria-activedescendant={box.active !== null ? box.optionId(box.active) : undefined}
                value={box.query}
                onChange={(e: ChangeEvent<HTMLInputElement>) => {
                    box.setQuery(e.target.value);
                    box.setActive(null);
                }}
                onKeyDown={onKeyDown}
            />
        </div>
    );
}

// The list's own padding (py-1), kept in view at either end.
const LIST_PADDING = 4;

const scrollIntoView = (list: HTMLElement | null, index: number, size: number) => {
    if (!list || index < 0) return;
    const top = index * size;
    const bottom = top + size + 2 * LIST_PADDING;
    if (top < list.scrollTop) list.scrollTop = top;
    else if (bottom > list.scrollTop + list.clientHeight) list.scrollTop = bottom - list.clientHeight;
};

const RowContext = createContext<{ start: number; size: number } | null>(null);

/**
 * The matching items, rendered only while in view (so thousands stay fast).
 * Rows are `itemHeight` px tall; `renderItem` draws each (default: a
 * ComboboxItem). Put ComboboxEmpty or ComboboxCreate inside for no matches.
 */
export function ComboboxList<T>({ renderItem, itemHeight = 35, children }: ComboboxListProps<T>) {
    const box = useCombobox<T>();
    const { itemHeightRef, listRef, query } = box;
    useLayoutEffect(() => {
        itemHeightRef.current = itemHeight;
    }, [itemHeightRef, itemHeight]);
    const rows = useVirtualList({ count: box.matches.length, itemHeight, scrollRef: listRef });
    // New search, new results: show them from the top.
    useEffect(() => {
        if (listRef.current) listRef.current.scrollTop = 0;
    }, [query, listRef]);
    return (
        <ul
            id={`${box.popup.id}-list`}
            role="listbox"
            aria-labelledby={box.listLabelledBy}
            aria-multiselectable={box.multiple || undefined}
            className="max-h-72 grow overflow-y-auto py-1 focus:ring-0 focus:outline-hidden"
            ref={listRef}
        >
            <div style={{ height: `${rows.totalSize}px`, width: '100%', position: 'relative' }}>
                {rows.items.map((row) => {
                    const item = box.matches[row.index];
                    return (
                        <RowContext.Provider key={box.keyOf(item)} value={{ start: row.start, size: row.size }}>
                            {renderItem ? renderItem(item) : <ComboboxItem item={item} />}
                        </RowContext.Provider>
                    );
                })}
            </div>
            {children}
        </ul>
    );
}

/** One item in a ComboboxList: a check when chosen, then its text (or your own content). */
export function ComboboxItem<T>({ item, className, children }: ComboboxItemProps<T>) {
    const box = useCombobox<T>();
    const row = useContext(RowContext);
    const key = box.keyOf(item);
    const chosen = box.chosen.includes(key);
    return (
        <li
            id={box.optionId(key)}
            role="option"
            aria-selected={chosen}
            data-highlighted={box.active === key || undefined}
            style={row ? { height: `${row.size}px`, transform: `translateY(${row.start}px)` } : undefined}
            onMouseMove={() => box.active !== key && box.setActive(key)}
            onClick={() => box.toggle(key)}
            className={cx(
                'hover:bg-muted data-highlighted:bg-muted grid w-full cursor-pointer grid-cols-[1rem_1fr] items-center gap-2 px-3 py-2 text-sm outline-hidden select-none',
                row && 'absolute top-0 left-0',
                className,
            )}
        >
            <span className="text-primary col-start-1" aria-hidden>
                {chosen && <CheckIcon />}
            </span>
            <span className="col-start-2 truncate">{children ?? box.textOf(item)}</span>
        </li>
    );
}

/** Shown when the list has nothing: the search matches nothing, or there are no items (yet). */
export function ComboboxEmpty({ children }: { children?: ReactNode }) {
    const box = useCombobox();
    const m = useMessages();
    if (box.matches.length) return null;
    return <li className="text-muted-foreground cursor-not-allowed px-3 py-2 text-sm">{children ?? m.noResults}</li>;
}

/**
 * Offered when the search matches nothing: adds what was typed (Enter works
 * too). `children` renders the row from the text (default "Add …").
 */
export function ComboboxCreate({ onCreate, children }: ComboboxCreateProps) {
    const box = useCombobox();
    const m = useMessages();
    const { createRef } = box;
    useEffect(() => {
        createRef.current = onCreate;
        return () => {
            createRef.current = null;
        };
    }, [createRef, onCreate]);
    if (!box.query || box.matches.length) return null;
    return (
        <li
            role="option"
            aria-selected={false}
            className="hover:bg-muted cursor-pointer px-3 py-2 text-sm select-none"
            onClick={() => {
                onCreate(box.query);
                box.setQuery('');
            }}
        >
            {(children ?? m.add)(box.query)}
        </li>
    );
}

interface ItemReaders<T> {
    /** How to read an item's unique key (default: a string or number item itself, else its `key`). */
    itemKey: (item: T) => string;
    /** How to read an item's text, shown and searched (default: a string or number item itself, else its `text`). */
    itemText: (item: T) => string;
}
/** Optional for the items that read themselves; any other shape must say. */
type Readers<T> = [T] extends [string | number | { key: string; text: string }]
    ? Partial<ItemReaders<T>>
    : ItemReaders<T>;

interface ComboboxBaseProps<T> {
    items: readonly T[];
    /** Whether an item matches the search (default: its text contains it, whatever the case and accents, by the locale's rules). */
    filter?: (item: T, query: string) => boolean;
    /**
     * What's typed in the search, as it changes ("" as the panel closes): for items searched
     * elsewhere, e.g. on a server. Give `filter={() => true}` to show them as they come, and say
     * it's searching in ComboboxEmpty.
     */
    onQueryChange?: (query: string) => void;
    /** Chosen items that aren't in `items` (e.g. just created), so the field can still show them. */
    selectedItems?: readonly T[];
    /** Form field name: the chosen key is submitted with the form (with `multiple`, each key). */
    name?: string;
    /** The form won't submit without a value, as a native required field; said to assistive tech too. */
    required?: boolean;
    children: ReactNode;
}
/** `value` when you keep the choice; `defaultValue` for the first one when the combobox keeps its own. */
export type ComboboxProps<T> = ComboboxBaseProps<T> &
    Readers<T> &
    (
        | {
              multiple?: false;
              value?: string | null;
              defaultValue?: string | null;
              onValueChange?: (key: string) => void;
          }
        | {
              multiple: true;
              value?: readonly string[];
              defaultValue?: readonly string[];
              onValueChange?: (keys: string[]) => void;
          }
    );
export interface ComboboxTriggerProps extends Omit<ComponentProps<'div'>, 'children'> {
    /** Shown while nothing is chosen. */
    placeholder?: string;
    disabled?: boolean;
    /** Height, matching Button's: sm (32px), default (40px) or lg (44px). */
    size?: FieldSize;
    /** Your own display of the value (default: its text, or chips). */
    children?: ReactNode;
}
export interface ComboboxSearchProps {
    placeholder?: string;
    'aria-label'?: string;
}
export interface ComboboxListProps<T> {
    renderItem?: (item: T) => ReactNode;
    /** Height of every row, in px (default 35). */
    itemHeight?: number;
    children?: ReactNode;
}
export interface ComboboxItemProps<T> {
    item: T;
    className?: string;
    children?: ReactNode;
}
export interface ComboboxCreateProps {
    onCreate: (text: string) => void;
    children?: (text: string) => ReactNode;
}
