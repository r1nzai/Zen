import { act, fireEvent, render, screen } from '@testing-library/react';
import { StrictMode, useState } from 'react';

import InputGroup, { InputGroupAddon, InputGroupInput } from '../input-group';
import type { RateTable } from '../utils/fx';
import MoneyInput, { MoneyInputProps, useMoneyInput } from './index';

function Controlled(props: Partial<MoneyInputProps> & { onValue?: (v: number | null) => void }) {
    const [value, setValue] = useState<number | null>(props.value ?? 15200000);
    return (
        <MoneyInput
            aria-label="Amount"
            currency="INR"
            locale="en-IN"
            {...props}
            value={value}
            onValueChange={(v) => {
                setValue(v);
                props.onValue?.(v);
            }}
        />
    );
}

const input = () => screen.getByRole('textbox', { name: 'Amount' });
const type = (text: string) => fireEvent.change(input(), { target: { value: text } });

describe('MoneyInput', () => {
    it('shows the amount grouped for the locale, with the symbol', () => {
        render(<Controlled />);
        expect(input()).toHaveValue('1,52,000');
        expect(screen.getByText('₹')).toBeInTheDocument();
    });

    it('reports every keystroke, null while it isn’t an amount', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Controlled onValue={onValue} onValueCommit={onCommit} />);
        type('12');
        expect(onValue).toHaveBeenLastCalledWith(1200);
        type('12x');
        expect(onValue).toHaveBeenLastCalledWith(null);
        expect(onCommit).not.toHaveBeenCalled();
    });

    it('commits shorthand on blur and tidies the text', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Controlled onValue={onValue} onValueCommit={onCommit} />);
        fireEvent.focus(input());
        type('1.5L');
        expect(onValue).toHaveBeenLastCalledWith(15000000);
        expect(onCommit).not.toHaveBeenCalled();
        fireEvent.blur(input());
        expect(onCommit).toHaveBeenCalledExactlyOnceWith(15000000);
        expect(input()).toHaveValue('1,50,000');
    });

    it('works out a sum as it’s typed', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Controlled onValue={onValue} onValueCommit={onCommit} />);
        fireEvent.focus(input());
        type('1200 + 450.50 - 1k');
        expect(onValue).toHaveBeenLastCalledWith(65050);
        fireEvent.blur(input());
        expect(onCommit).toHaveBeenCalledWith(65050);
        expect(input()).toHaveValue('650.50');
    });

    it('commits on Enter; Escape goes back to the amount before the edit, and says so', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        const onCancel = vi.fn();
        render(<Controlled onValue={onValue} onValueCommit={onCommit} onCancel={onCancel} />);
        type('10k');
        fireEvent.keyDown(input(), { key: 'Enter' });
        expect(onCommit).toHaveBeenLastCalledWith(1000000);
        type('999');
        expect(onValue).toHaveBeenLastCalledWith(99900);
        fireEvent.keyDown(input(), { key: 'Escape' });
        expect(input()).toHaveValue('10,000');
        expect(onValue).toHaveBeenLastCalledWith(1000000);
        expect(onCommit).toHaveBeenCalledTimes(1);
        expect(onCancel).toHaveBeenCalled();
    });

    it('explains text that isn’t an amount, and commits nothing', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Controlled onValue={onValue} onValueCommit={onCommit} />);
        type('five bananas');
        fireEvent.blur(input());
        expect(onValue).toHaveBeenLastCalledWith(null);
        expect(onCommit).not.toHaveBeenCalled();
        expect(input()).toHaveValue('five bananas');
        expect(screen.getByRole('alert')).toHaveTextContent('Not an amount. Try 32,740 or 1.5L.');
        expect(input()).toHaveAttribute('aria-invalid', 'true');
        expect(input()).toHaveAccessibleDescription(/Not an amount/);
    });

    it('refuses negatives and empty unless allowed', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Controlled onValue={onValue} onValueCommit={onCommit} />);
        type('-50');
        expect(onValue).toHaveBeenLastCalledWith(null);
        fireEvent.blur(input());
        expect(screen.getByRole('alert')).toHaveTextContent("Amount can't be negative.");
        type('');
        fireEvent.blur(input());
        expect(screen.getByRole('alert')).toHaveTextContent('Enter an amount.');
        expect(onCommit).not.toHaveBeenCalled();
    });

    it('allows empty (null) and negatives when asked', () => {
        const onCommit = vi.fn();
        render(<Controlled allowEmpty allowNegative onValueCommit={onCommit} />);
        type('');
        fireEvent.blur(input());
        expect(onCommit).toHaveBeenLastCalledWith(null);
        type('-50');
        fireEvent.blur(input());
        expect(onCommit).toHaveBeenLastCalledWith(-5000);
    });

    it('keeps the amount it shows when left untouched, in a comma-decimal locale', () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Controlled currency="EUR" locale="fr" value={150} onValue={onValue} onValueCommit={onCommit} />);
        expect(input()).toHaveValue('1,50');
        fireEvent.focus(input());
        fireEvent.blur(input());
        expect(onValue).not.toHaveBeenCalled();
        expect(onCommit).not.toHaveBeenCalled();
        expect(input()).toHaveValue('1,50');
    });

    it('shows an amount set from outside, typed in or not', () => {
        function Owner() {
            const [value, setValue] = useState<number | null>(1200);
            return (
                <>
                    <MoneyInput
                        aria-label="Amount"
                        currency="USD"
                        locale="en-US"
                        value={value}
                        onValueChange={setValue}
                    />
                    <button onClick={() => setValue(99900)}>Set</button>
                </>
            );
        }
        render(<Owner />);
        type('5');
        fireEvent.blur(input());
        fireEvent.click(screen.getByRole('button', { name: 'Set' }));
        expect(input()).toHaveValue('999');
    });

    it('uses the locale: dollars in en-US', () => {
        render(
            <MoneyInput aria-label="Amount" value={15200000} onValueChange={() => {}} currency="USD" locale="en-US" />,
        );
        expect(input()).toHaveValue('152,000');
        expect(screen.getByText('$')).toBeInTheDocument();
    });

    it('the start slot replaces the symbol', () => {
        render(<Controlled start={<InputGroupAddon>INR ▾</InputGroupAddon>} />);
        expect(screen.getByText('INR ▾')).toBeInTheDocument();
        expect(screen.queryByText('₹')).toBeNull();
    });
});

describe('useMoneyInput', () => {
    it('drives your own field', () => {
        const onChange = vi.fn();
        function Custom() {
            const money = useMoneyInput({
                value: null,
                onValueChange: onChange,
                currency: 'USD',
                locale: 'en-US',
                allowEmpty: true,
            });
            return (
                <InputGroup>
                    <InputGroupInput aria-label="Amount" {...money.inputProps} />
                    <InputGroupAddon>USD</InputGroupAddon>
                </InputGroup>
            );
        }
        render(<Custom />);
        type('2.5k');
        fireEvent.blur(input());
        expect(onChange).toHaveBeenCalledWith(250000);
        expect(input()).toHaveValue('2,500');
    });
});

describe('MoneyInput convert', () => {
    const TABLE: RateTable = { base: 'EUR', date: '2026-09-29', rates: { INR: 100, USD: 1.25 } };
    // 1 USD = 80 INR.
    function Converting(
        props: Partial<MoneyInputProps> & {
            onValue?: (v: number | null) => void;
            onForeign?: (f: unknown) => void;
            load?: () => unknown;
        },
    ) {
        const [value, setValue] = useState<number | null>(props.value ?? null);
        return (
            <MoneyInput
                aria-label="Amount"
                currency="INR"
                locale="en-IN"
                allowEmpty
                {...props}
                value={value}
                onValueChange={(v) => {
                    setValue(v);
                    props.onValue?.(v);
                }}
                convert={{
                    currencies: ['USD', 'GBP'],
                    loadRates: (props.load as never) ?? (() => Promise.resolve(TABLE)),
                    source: 'ECB',
                    onForeign: props.onForeign,
                }}
            />
        );
    }
    const pick = async (code: string) => {
        fireEvent.click(screen.getByRole('button', { name: /^Currency:/ }));
        fireEvent.click(screen.getByRole('menuitem', { name: new RegExp(`^${code}`), hidden: true }));
    };

    it('takes the currency code in any case', async () => {
        render(<Converting currency="inr" />);
        expect(screen.getByRole('button', { name: /^Currency:/ })).toHaveTextContent('₹');
        await pick('USD');
        await screen.findByText(/1 USD = ₹80\.00 \(ECB/);
    });

    it('says which prop is wrong when the currency isn’t a code', () => {
        const error = vi.spyOn(console, 'error').mockImplementation(() => {});
        expect(() => render(<MoneyInput aria-label="Amount" currency="US" />)).toThrow(
            new RangeError('MoneyInput: currency "US" isn’t an ISO 4217 code, such as "USD"'),
        );
        error.mockRestore();
    });

    it('offers only currencies the rates have, once loaded', async () => {
        render(<Converting />);
        await pick('USD');
        await screen.findByText(/1 USD = ₹80\.00 \(ECB/);
        fireEvent.click(screen.getByRole('button', { name: /^Currency:/ }));
        expect(screen.queryByRole('menuitem', { name: /^GBP/, hidden: true })).toBeNull();
        expect(screen.getByRole('menuitem', { name: /^INR/, hidden: true })).toBeInTheDocument();
    });

    it('reports the converted amount as it’s typed, and shows it in the home currency on commit', async () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        const onForeign = vi.fn();
        render(<Converting onValue={onValue} onValueCommit={onCommit} onForeign={onForeign} />);
        await pick('USD');
        await screen.findByText(/1 USD =/);
        type('10');
        expect(screen.getByText(/≈ ₹800\.00/)).toBeInTheDocument();
        expect(onValue).toHaveBeenLastCalledWith(80000);
        expect(onForeign).toHaveBeenLastCalledWith({ currency: 'USD', amount: 1000, rate: 80, date: '2026-09-29' });
        fireEvent.blur(input());
        expect(onCommit).toHaveBeenCalledExactlyOnceWith(80000);
        expect(onForeign).toHaveBeenLastCalledWith({ currency: 'USD', amount: 1000, rate: 80, date: '2026-09-29' });
        expect(input()).toHaveValue('800');
        expect(input()).toHaveAccessibleDescription(/Converted from \$10\.00 at 80\.0000/);
    });

    it('reports the converted amount only once the rate is here', async () => {
        const onValue = vi.fn();
        let resolve: (t: typeof TABLE) => void = () => {};
        const load = () => new Promise((r) => (resolve = r));
        render(<Converting onValue={onValue} load={load} />);
        type('10');
        expect(onValue).toHaveBeenLastCalledWith(1000);
        await pick('USD');
        expect(onValue).toHaveBeenLastCalledWith(null);
        expect(screen.getByText(/Getting today’s rate/)).toBeInTheDocument();
        await act(async () => resolve(TABLE));
        expect(onValue).toHaveBeenLastCalledWith(80000);
    });

    it("won't commit without a rate, and says why", async () => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Converting onValue={onValue} onValueCommit={onCommit} load={() => null} />);
        await pick('USD');
        await screen.findByText(/Couldn’t get exchange rates/);
        type('10');
        fireEvent.blur(input());
        expect(onValue).toHaveBeenLastCalledWith(null);
        expect(onCommit).not.toHaveBeenCalled();
        expect(screen.getByRole('alert')).toHaveTextContent("Couldn't get today's exchange rate.");
    });

    it.each([
        ['a rate of 0', { ...TABLE, rates: { INR: 100, USD: 0 } }],
        ['a rate that isn’t a number', { ...TABLE, rates: { INR: 100, USD: '1.25' } }],
        ['a date that isn’t one', { ...TABLE, date: '2026-02-31' }],
        ['no rates', { base: 'EUR', date: '2026-09-29' }],
    ])('takes rates with %s as none, and says so', async (_, table) => {
        const onValue = vi.fn();
        const onCommit = vi.fn();
        render(<Converting onValue={onValue} onValueCommit={onCommit} load={() => Promise.resolve(table)} />);
        await pick('USD');
        await screen.findByText(/Couldn’t get exchange rates/);
        type('10');
        fireEvent.blur(input());
        expect(onValue).toHaveBeenLastCalledWith(null);
        expect(onCommit).not.toHaveBeenCalled();
    });

    it('shows the rate’s day as the locale writes it', async () => {
        render(<Converting locale="de-DE" load={() => ({ ...TABLE, date: '2026-9-3' })} />);
        await pick('USD');
        expect(await screen.findByText(/\(ECB, 3\. Sept\.\)/)).toBeInTheDocument();
    });

    it('Escape goes back to the home currency and the amount before the edit', async () => {
        const onValue = vi.fn();
        const onForeign = vi.fn();
        render(<Converting value={5000} onValue={onValue} onForeign={onForeign} />);
        await pick('USD');
        await screen.findByText(/1 USD =/);
        type('10');
        expect(onValue).toHaveBeenLastCalledWith(80000);
        fireEvent.keyDown(input(), { key: 'Escape' });
        expect(input()).toHaveValue('50');
        expect(onValue).toHaveBeenLastCalledWith(5000);
        expect(onForeign).toHaveBeenLastCalledWith(null);
        expect(screen.getByRole('button', { name: /^Currency: INR/ })).toBeInTheDocument();
    });

    it('loads the rate under StrictMode (effects mounted twice)', async () => {
        render(
            <StrictMode>
                <Converting />
            </StrictMode>,
        );
        await pick('USD');
        expect(await screen.findByText(/1 USD = ₹80\.00/)).toBeInTheDocument();
    });

    it('opens on a saved foreign amount', async () => {
        render(
            <MoneyInput
                aria-label="Amount"
                value={80000}
                onValueChange={() => {}}
                currency="INR"
                locale="en-IN"
                convert={{
                    currencies: ['USD'],
                    loadRates: () => TABLE,
                    initial: { currency: 'USD', amount: 1000, rate: 80, date: '2026-09-29' },
                }}
            />,
        );
        expect(input()).toHaveValue('10');
        expect(await screen.findByText(/1 USD = ₹80\.00/)).toBeInTheDocument();
    });

    it('takes the input’s own props, and runs your handlers as well as its own', () => {
        const onChange = vi.fn();
        const onCommit = vi.fn();
        const onBlur = vi.fn();
        render(
            <MoneyInput
                aria-label="Cost"
                placeholder="Cost"
                name="cost"
                aria-describedby="note"
                value={null}
                allowEmpty
                onValueChange={onChange}
                onValueCommit={onCommit}
                onBlur={onBlur}
                currency="INR"
                locale="en-IN"
            />,
        );
        const input = screen.getByRole('textbox', { name: 'Cost' });
        expect(input).toHaveAttribute('placeholder', 'Cost');
        expect(input).not.toHaveAttribute('name');
        expect(input.getAttribute('aria-describedby')).toContain('note');
        fireEvent.change(input, { target: { value: '1200' } });
        fireEvent.blur(input);
        expect(onBlur).toHaveBeenCalledTimes(1);
        expect(onChange).toHaveBeenCalledWith(120000);
        expect(onCommit).toHaveBeenCalledWith(120000); // its own blur still commits
    });
});
