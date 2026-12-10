import { act, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';

import { renderToString } from 'react-dom/server';

import Select, { SelectGroup, SelectItem, SelectSeparator } from './index';

const OPTIONS = [
    { value: 'inr', label: 'Indian rupee' },
    { value: 'usd', label: 'US dollar' },
    { value: 'eur', label: 'Euro', disabled: true },
    { value: 'gbp', label: 'British pound' },
];
const ITEMS = OPTIONS.map((o) => (
    <SelectItem key={o.value} value={o.value} disabled={o.disabled}>
        {o.label}
    </SelectItem>
));

function Controlled({ onValue }: { onValue?: (v: string) => void }) {
    const [value, setValue] = useState<string | null>('usd');
    return (
        <Select
            aria-label="Currency"
            name="currency"
            value={value}
            onValueChange={(v) => {
                setValue(v);
                onValue?.(v);
            }}
        >
            {ITEMS}
        </Select>
    );
}

const trigger = () => screen.getByRole('combobox', { name: 'Currency' });
const listbox = () => screen.getByRole('listbox', { hidden: true });
const option = (name: string) => screen.getByRole('option', { name, hidden: true });

describe('Select', () => {
    it('shows the chosen label on a listbox trigger, with a hidden form value', () => {
        const { container } = render(<Controlled />);
        expect(trigger()).toHaveTextContent('US dollar');
        expect(trigger()).toHaveAttribute('aria-haspopup', 'listbox');
        expect(trigger()).toHaveAttribute('aria-expanded', 'false');
        expect(container.querySelector('input[type=hidden][name]')).toHaveAttribute('value', 'usd');
        expect(option('US dollar')).toHaveAttribute('aria-selected', 'true');
    });

    it('is a select-only combobox for its listbox, named by its label', () => {
        render(<Controlled />);
        expect(trigger()).toHaveAttribute('aria-controls', listbox().parentElement!.id);
        expect(listbox()).toHaveAccessibleName('Currency');
        expect(trigger()).not.toHaveAttribute('aria-activedescendant');
    });

    it('opens from the keyboard on the chosen option, keeping focus, and arrows skip disabled ones', () => {
        render(<Controlled />);
        trigger().focus();
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        expect(trigger()).toHaveAttribute('aria-expanded', 'true');
        expect(trigger()).toHaveFocus();
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('US dollar').id);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('British pound').id); // Euro is disabled
        fireEvent.keyDown(trigger(), { key: 'Home' });
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('Indian rupee').id);
    });

    it('chooses with Enter and closes', () => {
        const onValue = vi.fn();
        render(<Controlled onValue={onValue} />);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        fireEvent.keyDown(trigger(), { key: 'End' });
        fireEvent.keyDown(trigger(), { key: 'Enter' });
        expect(onValue).toHaveBeenCalledWith('gbp');
        expect(trigger()).toHaveTextContent('British pound');
        expect(trigger()).toHaveAttribute('aria-expanded', 'false');
    });

    it('Alt+ArrowDown opens without moving; Alt+ArrowUp chooses and closes', () => {
        const onValue = vi.fn();
        render(<Controlled onValue={onValue} />);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown', altKey: true });
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('US dollar').id);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        fireEvent.keyDown(trigger(), { key: 'ArrowUp', altKey: true });
        expect(onValue).toHaveBeenCalledWith('gbp');
        expect(trigger()).toHaveAttribute('aria-expanded', 'false');
        expect(trigger()).not.toHaveAttribute('aria-activedescendant');
    });

    it('Home and End open it on the first or last option', () => {
        render(<Controlled />);
        fireEvent.keyDown(trigger(), { key: 'End' });
        expect(trigger()).toHaveAttribute('aria-expanded', 'true');
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('British pound').id);
        fireEvent.keyDown(trigger(), { key: 'Escape' });
        fireEvent.keyDown(trigger(), { key: 'Home' });
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('Indian rupee').id);
    });

    it('Tab chooses the active option, closes, and lets focus move on', () => {
        const onValue = vi.fn();
        render(<Controlled onValue={onValue} />);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        const moved = fireEvent.keyDown(trigger(), { key: 'Tab' });
        expect(moved).toBe(true);
        expect(onValue).toHaveBeenCalledWith('gbp');
        expect(trigger()).toHaveAttribute('aria-expanded', 'false');
    });

    it('Escape closes without choosing', () => {
        const onValue = vi.fn();
        render(<Controlled onValue={onValue} />);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        fireEvent.keyDown(trigger(), { key: 'Escape' });
        expect(onValue).not.toHaveBeenCalled();
        expect(trigger()).toHaveAttribute('aria-expanded', 'false');
    });

    it('says when it is required and when its field has an error; disabled, it is out of the tab order', () => {
        render(
            <>
                <Select aria-label="Kind" required aria-invalid>
                    <SelectItem value="in">In</SelectItem>
                </Select>
                <Select aria-label="Off" disabled>
                    <SelectItem value="in">In</SelectItem>
                </Select>
            </>,
        );
        const kind = screen.getByRole('combobox', { name: 'Kind' });
        expect(kind).toHaveAttribute('aria-required', 'true');
        expect(kind).toHaveAttribute('aria-invalid', 'true');
        expect(screen.getByRole('combobox', { name: 'Off' })).toBeDisabled();
    });

    it('jumps to an option by typing its start', () => {
        render(<Controlled />);
        fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
        fireEvent.keyDown(trigger(), { key: 'b' });
        expect(trigger()).toHaveAttribute('aria-activedescendant', option('British pound').id);
    });

    describe('typing to jump, as a native select does', () => {
        let now = 1_000_000;
        beforeEach(() => {
            vi.spyOn(Date, 'now').mockImplementation(() => now);
        });
        afterEach(() => {
            vi.restoreAllMocks();
        });
        const active = () =>
            document.getElementById(trigger().getAttribute('aria-activedescendant') ?? '')?.textContent;
        const type = (text: string) => text.split('').forEach((key) => fireEvent.keyDown(trigger(), { key }));

        it('the same letter again moves on to the next option starting with it, round to the first', () => {
            render(
                <Select aria-label="Currency">
                    <SelectItem value="apple">Apple</SelectItem>
                    <SelectItem value="banana">Banana</SelectItem>
                    <SelectItem value="blueberry">Blueberry</SelectItem>
                    <SelectItem value="cherry">Cherry</SelectItem>
                </Select>,
            );
            fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
            type('b');
            expect(active()).toBe('Banana');
            type('b');
            expect(active()).toBe('Blueberry');
            type('b');
            expect(active()).toBe('Banana');
            now += 1000;
            type('b');
            expect(active()).toBe('Blueberry');
        });

        it('a space while typing is part of what is searched for, not a choice', () => {
            const onValue = vi.fn();
            render(
                <Select aria-label="Currency" onValueChange={onValue}>
                    <SelectItem value="ae">United Arab Emirates</SelectItem>
                    <SelectItem value="gb">United Kingdom</SelectItem>
                    <SelectItem value="us">United States</SelectItem>
                </Select>,
            );
            fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
            type('united k');
            expect(onValue).not.toHaveBeenCalled();
            expect(trigger()).toHaveAttribute('aria-expanded', 'true');
            expect(active()).toBe('United Kingdom');
            // Once the typing has stopped, Space chooses.
            now += 1000;
            type(' ');
            expect(onValue).toHaveBeenCalledWith('gb');
        });

        it("matches whatever the case and accents, by the locale's rules", () => {
            render(
                <Select aria-label="Currency">
                    <SelectItem value="ist">İstanbul</SelectItem>
                    <SelectItem value="istria">Istria</SelectItem>
                    <SelectItem value="cafe">Café</SelectItem>
                    <SelectItem value="cafeteria">Cafeteria</SelectItem>
                </Select>,
            );
            fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
            type('cafe');
            expect(active()).toBe('Café');
            now += 1000;
            type('ist');
            expect(active()).toBe('İstanbul');
        });
    });

    it('chooses on click, but not a disabled option', () => {
        const onValue = vi.fn();
        render(<Controlled onValue={onValue} />);
        fireEvent.click(option('Euro'));
        expect(onValue).not.toHaveBeenCalled();
        act(() => {
            fireEvent.click(option('Indian rupee'));
        });
        expect(onValue).toHaveBeenCalledWith('inr');
    });

    it('shows the placeholder when nothing is chosen', () => {
        render(
            <Select aria-label="Currency" value={null} onValueChange={() => {}} placeholder="Pick one">
                {ITEMS}
            </Select>,
        );
        expect(trigger()).toHaveTextContent('Pick one');
        // Dimmer than a chosen value, so it can't pass for one.
        expect(screen.getByText('Pick one')).toHaveClass(
            'text-[color:oklch(var(--muted-foreground)/var(--zen-placeholder))]',
        );
    });

    describe('SelectItem, SelectGroup, SelectSeparator', () => {
        const Currencies = ({
            value = 'usd',
            onChange = () => {},
        }: {
            value?: string;
            onChange?: (v: string) => void;
        }) => (
            <Select aria-label="Currency" value={value} onValueChange={onChange}>
                <SelectGroup label="Popular">
                    <SelectItem value="usd">US dollar</SelectItem>
                    <SelectItem value="eur" label="Euro">
                        <span>€</span> Euro
                    </SelectItem>
                </SelectGroup>
                <SelectSeparator />
                <SelectGroup label="Other">
                    <SelectItem value="jpy" disabled>
                        Japanese yen
                    </SelectItem>
                    <SelectItem value="inr">Indian rupee</SelectItem>
                </SelectGroup>
            </Select>
        );

        it('shows the chosen item in the field, also in server HTML', () => {
            expect(renderToString(<Currencies value="eur" />)).toContain('Euro');
            render(<Currencies value="inr" />);
            expect(trigger()).toHaveTextContent('Indian rupee');
        });

        it('groups are labelled, separators are not options', () => {
            render(<Currencies />);
            expect(screen.getAllByRole('group', { hidden: true }).map((g) => g.getAttribute('aria-label'))).toEqual([
                'Popular',
                'Other',
            ]);
            expect(screen.getAllByRole('option', { hidden: true })).toHaveLength(4);
            expect(screen.getByRole('separator', { hidden: true })).toBeInTheDocument();
        });

        it('arrow keys cross groups and skip disabled items; Enter chooses', () => {
            const onChange = vi.fn();
            render(<Currencies value="eur" onChange={onChange} />);
            fireEvent.keyDown(trigger(), { key: 'ArrowDown' });
            fireEvent.keyDown(trigger(), { key: 'ArrowDown' }); // from Euro: yen is disabled, so Indian rupee
            expect(trigger()).toHaveAttribute('aria-activedescendant', expect.stringMatching(/inr$/));
            fireEvent.keyDown(trigger(), { key: 'Enter' });
            expect(onChange).toHaveBeenCalledWith('inr');
        });

        it('typing on the closed field opens it on a matching item', () => {
            render(<Currencies />);
            fireEvent.keyDown(trigger(), { key: 'i' });
            expect(trigger()).toHaveAttribute('aria-expanded', 'true');
            expect(trigger()).toHaveAttribute('aria-activedescendant', expect.stringMatching(/inr$/));
        });

        it('items inside your own components report their text once mounted', () => {
            const Wrapped = ({ value, children }: { value: string; children: string }) => (
                <SelectItem value={value}>{children}</SelectItem>
            );
            render(
                <Select aria-label="Size" value="m" onValueChange={() => {}}>
                    <Wrapped value="s">Small</Wrapped>
                    <Wrapped value="m">Medium</Wrapped>
                </Select>,
            );
            expect(screen.getByRole('combobox', { name: 'Size' })).toHaveTextContent('Medium');
        });
    });
});
