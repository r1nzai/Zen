import { render, screen } from '@testing-library/react';

import Combobox, { ComboboxList, ComboboxPopup, ComboboxTrigger } from '../combobox';
import Input from '../input';
import MonthPicker from '../month-picker';
import RadioCards, { RadioCard } from '../radio-cards';
import RadioGroup, { Radio } from '../radio-group';
import Segmented, { SegmentedItem } from '../segmented';
import Select, { SelectItem } from '../select';
import ToggleGroup, { ToggleGroupItem } from '../toggle-group';
import Field, { FormMessage } from './index';

describe('Field', () => {
    it('labels the control and links its hint', () => {
        render(
            <Field label="Email" hint="We never share it.">
                <Input type="email" />
            </Field>,
        );
        const input = screen.getByLabelText('Email');
        expect(input).toHaveAccessibleDescription('We never share it.');
        expect(input).not.toHaveAttribute('aria-invalid');
    });

    it('shows an error, marks the control invalid, and keeps its own id', () => {
        render(
            <Field label="Amount" error="Enter an amount.">
                <Input id="amount" />
            </Field>,
        );
        const input = screen.getByLabelText('Amount');
        expect(input).toHaveAttribute('id', 'amount');
        expect(input).toHaveAttribute('aria-invalid', 'true');
        expect(input).toHaveAccessibleDescription('Enter an amount.');
        expect(screen.getByRole('alert')).toHaveTextContent('Enter an amount.');
    });
});

describe('FormMessage', () => {
    it('uses an alert for errors and a status otherwise', () => {
        const { rerender } = render(<FormMessage tone="negative">Wrong password.</FormMessage>);
        expect(screen.getByRole('alert')).toHaveTextContent('Wrong password.');
        rerender(<FormMessage>Check your email.</FormMessage>);
        expect(screen.getByRole('status')).toHaveTextContent('Check your email.');
    });
});

describe('Field with Zen controls', () => {
    it('wires a Select: label, hint, error', () => {
        render(
            <Field label="Currency" hint="Used for every amount." error="Pick one.">
                <Select value={null} onValueChange={() => {}}>
                    <SelectItem value="inr">INR</SelectItem>
                </Select>
            </Field>,
        );
        const field = screen.getByRole('combobox', { name: 'Currency' });
        expect(field).toHaveAccessibleDescription('Pick one.');
        expect(field).toHaveAttribute('aria-invalid', 'true');
        expect(screen.getByRole('listbox', { hidden: true })).toHaveAccessibleName('Currency');
    });

    it('wires a MonthPicker', () => {
        render(
            <Field label="Start" hint="The first month it counts.">
                <MonthPicker value={null} onValueChange={() => {}} locale="en-IN" />
            </Field>,
        );
        expect(screen.getByRole('combobox', { name: 'Start' })).toHaveAccessibleDescription(
            'The first month it counts.',
        );
    });

    it('wires a Combobox, whose field is nested in it', () => {
        render(
            <Field label="Account" error="Choose an account.">
                <Combobox
                    items={['Checking']}
                    itemKey={(a) => a}
                    itemText={(a) => a}
                    value={null}
                    onValueChange={() => {}}
                >
                    <ComboboxTrigger placeholder="Pick" />
                    <ComboboxPopup>
                        <ComboboxList />
                    </ComboboxPopup>
                </Combobox>
            </Field>,
        );
        const field = screen.getByRole('combobox', { name: 'Account' });
        expect(field).toHaveAccessibleDescription('Choose an account.');
        expect(field).toHaveAttribute('aria-invalid', 'true');
    });
});

describe('Field hint and error', () => {
    it('names a radio group, radio cards and a segmented control, with their hint and error', () => {
        const { rerender } = render(
            <>
                <Field label="Plan" hint="Change it any time.">
                    <RadioGroup>
                        <Radio value="free">Free</Radio>
                    </RadioGroup>
                </Field>
                <Field label="Palette" hint="Change it any time.">
                    <RadioCards>
                        <RadioCard value="violet">Violet</RadioCard>
                    </RadioCards>
                </Field>
                <Field label="View" hint="Change it any time.">
                    <Segmented>
                        <SegmentedItem value="list">List</SegmentedItem>
                    </Segmented>
                </Field>
            </>,
        );
        for (const name of ['Plan', 'Palette', 'View']) {
            const group = screen.getByRole('radiogroup', { name });
            expect(group).toHaveAccessibleDescription('Change it any time.');
            expect(group).not.toHaveAttribute('aria-invalid');
        }
        rerender(
            <>
                <Field label="Plan" error="Pick a plan.">
                    <RadioGroup>
                        <Radio value="free">Free</Radio>
                    </RadioGroup>
                </Field>
                <Field label="Palette" error="Pick a palette.">
                    <RadioCards>
                        <RadioCard value="violet">Violet</RadioCard>
                    </RadioCards>
                </Field>
                <Field label="View" error="Pick a view.">
                    <Segmented>
                        <SegmentedItem value="list">List</SegmentedItem>
                    </Segmented>
                </Field>
            </>,
        );
        for (const [name, error] of [
            ['Plan', 'Pick a plan.'],
            ['Palette', 'Pick a palette.'],
            ['View', 'Pick a view.'],
        ]) {
            const group = screen.getByRole('radiogroup', { name });
            expect(group).toHaveAccessibleDescription(error);
            expect(group).toHaveAttribute('aria-invalid', 'true');
        }
    });

    it('names a toggle group, with its hint', () => {
        render(
            <Field label="Filters" hint="Any number of them.">
                <ToggleGroup multiple>
                    <ToggleGroupItem value="paid">Paid</ToggleGroupItem>
                </ToggleGroup>
            </Field>,
        );
        expect(screen.getByRole('group', { name: 'Filters' })).toHaveAccessibleDescription('Any number of them.');
    });

    it('shows the error in place of the hint until it is fixed', () => {
        const { rerender } = render(
            <Field label="Amount" hint="In rupees." error="Enter an amount.">
                <Input />
            </Field>,
        );
        expect(screen.queryByText('In rupees.')).toBeNull();
        expect(screen.getByLabelText('Amount')).toHaveAccessibleDescription('Enter an amount.');
        rerender(
            <Field label="Amount" hint="In rupees.">
                <Input />
            </Field>,
        );
        expect(screen.getByLabelText('Amount')).toHaveAccessibleDescription('In rupees.');
    });

    it('htmlFor links a control inside other markup, and only that one', () => {
        render(
            <Field label="Tenure" hint="Up to 30 years." error="Too long." htmlFor="tenure">
                <div>
                    <Input id="tenure" />
                    <Select aria-label="Unit" value="years" onValueChange={() => {}}>
                        <SelectItem value="years">years</SelectItem>
                    </Select>
                </div>
            </Field>,
        );
        const tenure = screen.getByLabelText('Tenure');
        expect(tenure).toHaveAttribute('id', 'tenure');
        expect(tenure).toHaveAccessibleDescription('Too long.');
        expect(tenure).toHaveAttribute('aria-invalid', 'true');
        const unit = screen.getByRole('combobox', { name: 'Unit' });
        expect(unit).not.toHaveAttribute('aria-describedby');
        expect(unit).not.toHaveAttribute('aria-invalid');
    });

    it("doesn't repeat ids for a direct child that also reads the Field", () => {
        render(
            <Field label="Note" hint="Optional.">
                <Input aria-describedby="extra" />
            </Field>,
        );
        const ids = screen.getByLabelText('Note').getAttribute('aria-describedby')!.split(' ');
        expect(new Set(ids).size).toBe(ids.length);
        expect(ids).toContain('extra');
    });
});
