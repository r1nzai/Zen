import { fireEvent, render, screen } from '@testing-library/react';

import NumberField from './index';

const field = () => screen.getByRole('spinbutton');

describe('NumberField', () => {
    it('is a spin button showing the number the locale’s way', () => {
        render(<NumberField aria-label="Amount" defaultValue={1234.5} min={0} max={5000} locale="de-DE" />);
        expect(field()).toHaveValue('1.234,5');
        expect(field()).toHaveAttribute('aria-valuenow', '1234.5');
        expect(field()).toHaveAttribute('aria-valuemin', '0');
        expect(field()).toHaveAttribute('aria-valuemax', '5000');
    });

    it('reads what is typed, separators and all', () => {
        const onValueChange = vi.fn();
        render(<NumberField aria-label="Amount" locale="de-DE" onValueChange={onValueChange} />);
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '2.500,75' } });
        expect(onValueChange).toHaveBeenLastCalledWith(2500.75, { reason: 'input' });
        fireEvent.change(field(), { target: { value: '' } });
        expect(onValueChange).toHaveBeenLastCalledWith(null, { reason: 'input' });
    });

    it.each([
        ['de-DE', '1,234.5'],
        ['en-US', '5-3'],
        ['en-US', '1e3'],
        ['en-US', '1a2'],
        ['en-US', '12.3.4'],
    ])('in %s, takes nothing from %s: it isn’t a number', (locale, typed) => {
        const onValueChange = vi.fn();
        const onValueCommit = vi.fn();
        render(
            <NumberField
                aria-label="Amount"
                locale={locale}
                defaultValue={7}
                onValueChange={onValueChange}
                onValueCommit={onValueCommit}
            />,
        );
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: typed } });
        expect(onValueChange).not.toHaveBeenCalled();
        fireEvent.blur(field());
        expect(onValueCommit).toHaveBeenLastCalledWith(7, { reason: 'input' });
        expect(field()).toHaveValue('7');
    });

    it.each([
        ['en-US', { style: 'currency', currency: 'USD' } as const, '-$1,234.50', -1234.5],
        ['en-US', { style: 'unit', unit: 'kilometer' } as const, '12 km', 12],
        ['fr-FR', undefined, '1 234,5', 1234.5],
        ['en-IN', undefined, '1,52,000', 152000],
        ['ar-EG', undefined, '١٬٢٣٤٫٥', 1234.5],
    ])('in %s with %o, reads %s, as the field writes it', (locale, formatOptions, typed, expected) => {
        const onValueChange = vi.fn();
        render(
            <NumberField
                aria-label="Amount"
                locale={locale}
                formatOptions={formatOptions}
                onValueChange={onValueChange}
            />,
        );
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: typed } });
        expect(onValueChange).toHaveBeenLastCalledWith(expected, { reason: 'input' });
    });

    it('reads percentages as fractions', () => {
        const onValueChange = vi.fn();
        render(<NumberField aria-label="Rate" formatOptions={{ style: 'percent' }} onValueChange={onValueChange} />);
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '25%' } });
        expect(onValueChange).toHaveBeenLastCalledWith(0.25, { reason: 'input' });
    });

    it('reads a typed percentage as the very fraction it means', () => {
        const onValueCommit = vi.fn();
        render(
            <form data-testid="form">
                <NumberField
                    aria-label="Rate"
                    name="rate"
                    locale="en"
                    formatOptions={{ style: 'percent', maximumFractionDigits: 1 }}
                    onValueCommit={onValueCommit}
                />
            </form>,
        );
        for (const [typed, meant] of [
            ['33.3%', 0.333],
            ['14.3%', 0.143],
            ['0.7%', 0.007],
        ] as const) {
            fireEvent.focus(field());
            fireEvent.change(field(), { target: { value: typed } });
            fireEvent.blur(field());
            expect(onValueCommit).toHaveBeenLastCalledWith(meant, { reason: 'input' });
            expect(field()).toHaveAttribute('aria-valuenow', String(meant));
            expect(new FormData(screen.getByTestId('form') as HTMLFormElement).get('rate')).toBe(String(meant));
        }
    });

    it('arrow keys step without float drift; Page keys take large steps; Home and End go to the ends', () => {
        render(<NumberField aria-label="Rate" defaultValue={0.1} step={0.1} min={0} max={10} />);
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        expect(field()).toHaveAttribute('aria-valuenow', '0.3');
        fireEvent.keyDown(field(), { key: 'PageUp' });
        expect(field()).toHaveAttribute('aria-valuenow', '1.3');
        fireEvent.keyDown(field(), { key: 'End' });
        expect(field()).toHaveAttribute('aria-valuenow', '10');
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        expect(field()).toHaveAttribute('aria-valuenow', '10');
        fireEvent.keyDown(field(), { key: 'Home' });
        expect(field()).toHaveAttribute('aria-valuenow', '0');
    });

    it('steps from between two steps to the next one, as a native number field does', () => {
        const after = (from: number, key: string) => {
            const { unmount } = render(<NumberField aria-label="n" defaultValue={from} />);
            fireEvent.keyDown(field(), { key });
            const now = field().getAttribute('aria-valuenow');
            unmount();
            return now;
        };
        expect(after(2.5, 'ArrowUp')).toBe('3');
        expect(after(2.7, 'ArrowUp')).toBe('3');
        expect(after(2.3, 'ArrowDown')).toBe('2');
        expect(after(-2.5, 'ArrowDown')).toBe('-3');
        expect(after(-2.5, 'ArrowUp')).toBe('-2');
        // Page Up lands on the furthest step within its ten.
        expect(after(2.5, 'PageUp')).toBe('12');
        // Ten steps of 0.57 are 5.7, though 0.57 * 10 is 5.699999999999999.
        render(<NumberField aria-label="n" defaultValue={0} step={0.57} />);
        fireEvent.keyDown(field(), { key: 'PageUp' });
        expect(field()).toHaveAttribute('aria-valuenow', '5.7');
    });

    it('a step of 0 or less is no step: it steps by 1', () => {
        for (const step of [0, -2]) {
            const { unmount } = render(<NumberField aria-label="n" defaultValue={5} step={step} />);
            fireEvent.keyDown(field(), { key: 'ArrowUp' });
            expect(field()).toHaveAttribute('aria-valuenow', '6');
            fireEvent.keyDown(field(), { key: 'PageDown' });
            expect(field()).toHaveAttribute('aria-valuenow', '-4');
            unmount();
        }
    });

    it('steps by a step too small for JavaScript to write without an exponent', () => {
        render(
            <NumberField aria-label="n" defaultValue={0} step={1e-7} formatOptions={{ maximumFractionDigits: 7 }} />,
        );
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        expect(field()).toHaveAttribute('aria-valuenow', '1e-7');
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        expect(field()).toHaveAttribute('aria-valuenow', '2e-7');
    });

    it('with max below min, max is min, as in a native range', () => {
        render(<NumberField aria-label="n" defaultValue={12} min={10} max={5} />);
        expect(field()).toHaveAttribute('aria-valuemax', '10');
        fireEvent.keyDown(field(), { key: 'End' });
        expect(field()).toHaveAttribute('aria-valuenow', '10');
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '3' } });
        fireEvent.blur(field());
        expect(field()).toHaveAttribute('aria-valuenow', '10');
    });

    it('− and + step, and stop at the ends', () => {
        render(<NumberField aria-label="Guests" defaultValue={1} min={1} max={2} />);
        expect(screen.getByRole('button', { name: 'Decrease' })).toBeDisabled();
        fireEvent.click(screen.getByRole('button', { name: 'Increase' }));
        expect(field()).toHaveValue('2');
        expect(screen.getByRole('button', { name: 'Increase' })).toBeDisabled();
    });

    it('keeps within min and max once you leave it', () => {
        render(<NumberField aria-label="Guests" min={1} max={8} />);
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '20' } });
        fireEvent.blur(field());
        expect(field()).toHaveValue('8');
    });

    it('starts stepping from min when empty', () => {
        render(<NumberField aria-label="Guests" min={2} />);
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        expect(field()).toHaveValue('2');
    });

    it('says whether a change was a step, and by how much, or typed', () => {
        const onValueChange = vi.fn();
        render(<NumberField aria-label="Count" defaultValue={3} min={0} max={9} onValueChange={onValueChange} />);
        fireEvent.click(screen.getByRole('button', { name: 'Increase' }));
        expect(onValueChange).toHaveBeenLastCalledWith(4, { reason: 'step', delta: 1 });
        fireEvent.keyDown(field(), { key: 'PageDown' });
        expect(onValueChange).toHaveBeenLastCalledWith(0, { reason: 'step', delta: -10 });
        fireEvent.keyDown(field(), { key: 'End' });
        expect(onValueChange).toHaveBeenLastCalledWith(9, { reason: 'limit' });
    });

    it('leaves the number to its owner: a step not taken up changes nothing', () => {
        const onValueChange = vi.fn();
        render(<NumberField aria-label="Count" value={3} onValueChange={onValueChange} />);
        fireEvent.click(screen.getByRole('button', { name: 'Decrease' }));
        expect(onValueChange).toHaveBeenLastCalledWith(2, { reason: 'step', delta: -1 });
        expect(field()).toHaveValue('3');
    });

    it('commits each step, and what is typed once, on Enter or on leaving', () => {
        const onValueCommit = vi.fn();
        render(<NumberField aria-label="Count" defaultValue={1} max={10} onValueCommit={onValueCommit} />);
        fireEvent.keyDown(field(), { key: 'ArrowUp' });
        expect(onValueCommit).toHaveBeenLastCalledWith(2, { reason: 'step', delta: 1 });
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '1' } });
        fireEvent.change(field(), { target: { value: '12' } });
        expect(onValueCommit).toHaveBeenCalledTimes(1);
        fireEvent.keyDown(field(), { key: 'Enter' });
        expect(onValueCommit).toHaveBeenLastCalledWith(10, { reason: 'input' });
        expect(field()).toHaveValue('10');
        fireEvent.blur(field());
        expect(onValueCommit).toHaveBeenCalledTimes(2);
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '7' } });
        fireEvent.blur(field());
        expect(onValueCommit).toHaveBeenLastCalledWith(7, { reason: 'input' });
        expect(onValueCommit).toHaveBeenCalledTimes(3);
    });

    it('commits what is typed when its owner takes up only finished changes', () => {
        const onValueCommit = vi.fn();
        render(<NumberField aria-label="Count" value={3} max={10} onValueCommit={onValueCommit} />);
        fireEvent.focus(field());
        fireEvent.change(field(), { target: { value: '7' } });
        fireEvent.keyDown(field(), { key: 'Enter' });
        expect(onValueCommit).toHaveBeenLastCalledWith(7, { reason: 'input' });
    });

    it('submits the number with a form', () => {
        render(
            <form data-testid="form">
                <NumberField aria-label="Guests" name="guests" defaultValue={3} />
            </form>,
        );
        expect(new FormData(screen.getByTestId('form') as HTMLFormElement).get('guests')).toBe('3');
    });
});
