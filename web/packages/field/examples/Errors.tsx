import {
    ColorPicker,
    Combobox,
    ComboboxList,
    ComboboxPopup,
    ComboboxSearch,
    ComboboxTrigger,
    DatePicker,
    Field,
    Input,
    MoneyInput,
    MonthPicker,
    NumberField,
    Select,
    SelectItem,
    TagInput,
    Textarea,
    TimeField,
} from '@rinzai/zen';

/** Every control a Field names shows its error alike: a red border, with a red halo while it has focus. */
export default function Errors() {
    return (
        <div className="grid w-full max-w-2xl gap-4 sm:grid-cols-2">
            <Field label="Payee" error="Say who was paid.">
                <Input placeholder="Who was paid" />
            </Field>
            <Field label="Amount" error="Enter an amount.">
                <MoneyInput currency="USD" locale="en-US" />
            </Field>
            <Field label="Split between" error="One person at least.">
                <NumberField min={1} />
            </Field>
            <Field label="Category" error="Pick a category.">
                <Select placeholder="Pick one">
                    <SelectItem value="rent">Rent</SelectItem>
                    <SelectItem value="groceries">Groceries</SelectItem>
                </Select>
            </Field>
            <Field label="Account" error="Pick an account.">
                <Combobox items={['Checking', 'Savings']}>
                    <ComboboxTrigger placeholder="Pick an account" className="w-full" />
                    <ComboboxPopup>
                        <ComboboxSearch />
                        <ComboboxList />
                    </ComboboxPopup>
                </Combobox>
            </Field>
            <Field label="Due" error="Pick a day.">
                <DatePicker />
            </Field>
            <Field label="Month" error="Pick a month.">
                <MonthPicker />
            </Field>
            <Field label="Reminder at" error="Pick a time.">
                <TimeField />
            </Field>
            <Field label="Colour" error="Pick a colour.">
                <ColorPicker />
            </Field>
            <Field label="Labels" error="Add a label.">
                <TagInput placeholder="Add a label" />
            </Field>
            <Field label="Note" error="Say what it's for." className="sm:col-span-2">
                <Textarea placeholder="What it's for" />
            </Field>
        </div>
    );
}
