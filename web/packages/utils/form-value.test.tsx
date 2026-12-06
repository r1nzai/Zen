import { act, fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vite-plus/test';

import Combobox, { ComboboxTrigger } from '../combobox';
import ColorPicker from '../color-picker';
import DatePicker, { DateRangePicker } from '../date-picker';
import MoneyInput from '../money-input';
import MonthPicker from '../month-picker';
import NumberField from '../number-field';
import RangeSlider from '../range-slider';
import RepeatPicker from '../repeat-picker';
import Select, { SelectItem } from '../select';
import Slider from '../slider';
import TagInput from '../tag-input';
import TimeField from '../time-field';

const FRUIT = [
    { key: 'apple', text: 'Apple' },
    { key: 'pear', text: 'Pear' },
];

function Form() {
    return (
        <form aria-label="Entry">
            <Select aria-label="Kind" name="kind" defaultValue="out">
                <SelectItem value="in">In</SelectItem>
                <SelectItem value="out">Out</SelectItem>
            </Select>
            <DatePicker aria-label="Date" name="date" defaultValue="2026-09-30" locale="en-US" />
            <DateRangePicker
                aria-label="Trip"
                name="trip"
                defaultValue={{ start: '2026-09-01', end: '2026-09-05' }}
                locale="en-US"
            />
            <MonthPicker aria-label="Month" name="month" defaultValue="2026-09" locale="en-US" />
            <MoneyInput aria-label="Amount" name="amount" defaultValue={1250} currency="USD" locale="en-US" />
            <ColorPicker aria-label="Colour" name="colour" defaultValue="#ff0000" />
            <TagInput aria-label="Tags" name="tags" defaultValue={['food', 'trip']} />
            <Combobox items={FRUIT} multiple name="fruit" defaultValue={['pear']}>
                <ComboboxTrigger aria-label="Fruit" />
            </Combobox>
            <RepeatPicker name="repeat" defaultValue={{ every: 2, unit: 'week' }} locale="en-US" />
            <Slider aria-label="Share" name="share" defaultValue={40} />
            <RangeSlider label="Price" name="price" defaultValue={[10, 90]} />
        </form>
    );
}

const data = () => new FormData(screen.getByRole('form', { name: 'Entry' }) as HTMLFormElement);

describe('custom controls in a form', () => {
    it('submit their values under their names', () => {
        render(<Form />);
        const form = data();
        expect(form.get('kind')).toBe('out');
        expect(form.get('date')).toBe('2026-09-30');
        expect(form.get('trip')).toBe('2026-09-01/2026-09-05');
        expect(form.get('month')).toBe('2026-09');
        expect(form.get('amount')).toBe('1250');
        expect(form.get('colour')).toBe('#ff0000');
        expect(form.getAll('tags')).toEqual(['food', 'trip']);
        expect(form.getAll('fruit')).toEqual(['pear']);
        expect(JSON.parse(form.get('repeat') as string)).toEqual({ every: 2, unit: 'week', weekStartsOn: 0 });
        expect(form.get('share')).toBe('40');
        expect(form.getAll('price')).toEqual(['10', '90']);
    });

    it('go back to their first values when the form is reset', () => {
        render(<Form />);
        fireEvent.change(screen.getByRole('slider', { name: 'Share' }), { target: { value: '70' } });
        fireEvent.change(screen.getByRole('slider', { name: 'Minimum' }), { target: { value: '30' } });
        fireEvent.click(screen.getByRole('button', { name: 'Remove food' }));
        expect(data().get('share')).toBe('70');
        expect(data().getAll('tags')).toEqual(['trip']);
        act(() => (screen.getByRole('form', { name: 'Entry' }) as HTMLFormElement).reset());
        expect(data().get('share')).toBe('40');
        expect(data().getAll('price')).toEqual(['10', '90']);
        expect(data().getAll('tags')).toEqual(['food', 'trip']);
    });

    it('go back to their first values when the form is reset, with no name too, and submit nothing', () => {
        render(
            <form aria-label="Entry">
                <NumberField aria-label="Count" defaultValue={5} />
                <TagInput aria-label="Tags" defaultValue={['food', 'trip']} />
            </form>,
        );
        const count = screen.getByRole('spinbutton', { name: 'Count' }) as HTMLInputElement;
        fireEvent.keyDown(count, { key: 'ArrowUp' });
        fireEvent.keyDown(count, { key: 'ArrowUp' });
        fireEvent.click(screen.getByRole('button', { name: 'Remove food' }));
        expect(count.value).toBe('7');
        expect(screen.queryByText('food')).not.toBeInTheDocument();
        act(() => (screen.getByRole('form', { name: 'Entry' }) as HTMLFormElement).reset());
        expect(count.value).toBe('5');
        expect(screen.getByText('food')).toBeInTheDocument();
        expect([...data().keys()]).toEqual([]);
    });

    it("don't look disabled: what they add to the form is never :disabled, named or not", () => {
        const { container } = render(
            <form>
                <NumberField aria-label="Count" defaultValue={5} />
                <NumberField aria-label="Total" name="total" defaultValue={5} />
            </form>,
        );
        expect(container.querySelectorAll(':disabled')).toHaveLength(0);
        expect(container.querySelectorAll('.zen__input-group:has(:disabled)')).toHaveLength(0);
    });

    it('required: the form won’t submit until each control has a value, and each says it’s required', () => {
        const required = (filled: boolean) => (
            <form aria-label="Entry">
                <Select aria-label="Kind" name="kind" required value={filled ? 'in' : null} onValueChange={() => {}}>
                    <SelectItem value="in">In</SelectItem>
                </Select>
                <DatePicker aria-label="Date" name="date" required value={filled ? '2026-09-30' : null} />
                <DateRangePicker
                    aria-label="Trip"
                    name="trip"
                    required
                    value={filled ? { start: '2026-09-01', end: '2026-09-05' } : null}
                />
                <MonthPicker aria-label="Month" name="month" required value={filled ? '2026-09' : null} />
                <TimeField aria-label="Time" name="time" required value={filled ? '09:30' : null} />
                <TagInput aria-label="Tags" name="tags" required value={filled ? ['food'] : []} />
                <Combobox items={FRUIT} name="fruit" required value={filled ? 'pear' : null} onValueChange={() => {}}>
                    <ComboboxTrigger aria-label="Fruit" />
                </Combobox>
            </form>
        );
        const { rerender } = render(required(false));
        const form = screen.getByRole('form', { name: 'Entry' }) as HTMLFormElement;
        expect(form.checkValidity()).toBe(false);
        const invalid = Array.from(form.elements).filter((el) => !(el as HTMLInputElement).validity.valid);
        expect(invalid).toHaveLength(7);
        // ARIA doesn't allow aria-required on a button: the pickers' triggers leave it to the form.
        for (const name of ['Kind', 'Date', 'Trip', 'Month'])
            expect(screen.getByRole('button', { name })).not.toHaveAttribute('aria-required');
        expect(screen.getByRole('combobox', { name: 'Fruit' })).toHaveAttribute('aria-required', 'true');
        expect(screen.getByRole('textbox', { name: 'Tags' })).toHaveAttribute('aria-required', 'true');
        rerender(required(true));
        expect(form.checkValidity()).toBe(true);
    });
});

describe('a required control the form is refused for', () => {
    it('gets the keys the browser sent to its unseen required input', () => {
        render(
            <form>
                <Select aria-label="Kind" name="kind" required>
                    <SelectItem value="in">In</SelectItem>
                </Select>
            </form>,
        );
        const required = document.querySelector<HTMLInputElement>('input[required][aria-hidden]')!;
        required.focus();
        fireEvent.keyDown(required, { key: 'ArrowDown' });
        expect(screen.getByRole('button', { name: 'Kind' })).toHaveFocus();
    });
});
