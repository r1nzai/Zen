import { Button, Checkbox, DatePicker, Field, MoneyInput, Select, SelectItem } from '@rinzai/zen';
import { FormEvent, useState } from 'react';

/**
 * A plain form: each control submits under its `name`, `required` ones hold the form back until
 * they have a value, and Reset puts every one back to where it started.
 */
export default function Form() {
    const [sent, setSent] = useState<[string, string][] | null>(null);
    return (
        <form
            className="flex w-80 flex-col gap-4"
            onSubmit={(e: FormEvent<HTMLFormElement>) => {
                e.preventDefault();
                setSent([...new FormData(e.currentTarget)].map(([k, v]) => [k, String(v)]));
            }}
            onReset={() => setSent(null)}
        >
            <Field label="Category">
                <Select name="category" required placeholder="Pick a category">
                    <SelectItem value="rent">Rent</SelectItem>
                    <SelectItem value="food">Food</SelectItem>
                    <SelectItem value="travel">Travel</SelectItem>
                </Select>
            </Field>
            <Field label="Due">
                <DatePicker name="due" required locale="en-US" />
            </Field>
            <Field label="Amount" hint="Sent in cents.">
                <MoneyInput name="amount" currency="USD" locale="en-US" defaultValue={2500} />
            </Field>
            <Checkbox name="recurring" value="yes">
                Repeats every month
            </Checkbox>
            <div className="flex gap-2">
                <Button type="submit">Save</Button>
                <Button type="reset" variant="ghost">
                    Reset
                </Button>
            </div>
            {sent && (
                <pre className="text-muted-foreground text-xs">
                    {sent.map(([k, v]) => `${k}: ${v}`).join('\n')}
                </pre>
            )}
        </form>
    );
}
