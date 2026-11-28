import { DatePicker, type DateString, Field, parseDate } from '@rinzai/zen';
import { useState } from 'react';

// Rows from a bank's CSV: dates come as text, not all of them dates.
const IMPORTED = [
    { payee: 'City Water', date: '2026-9-3' },
    { payee: 'Corner Bakery', date: '2026-02-31' },
    { payee: 'Harbour Gym', date: '03/09/2026' },
];

/** Dates from elsewhere (an import, a URL) go through parseDate: a real one is a DateString, anything else null, to be picked. */
export default function FromText() {
    const [dates, setDates] = useState<(DateString | null)[]>(() => IMPORTED.map((row) => parseDate(row.date)));
    return (
        <div className="flex w-64 flex-col gap-4">
            {IMPORTED.map((row, i) => (
                <Field
                    key={row.payee}
                    label={row.payee}
                    error={dates[i] ? undefined : `"${row.date}" isn't a date: pick one.`}
                >
                    <DatePicker
                        value={dates[i]}
                        onValueChange={(date) => setDates((d) => d.map((old, j) => (j === i ? date : old)))}
                        locale="en-US"
                    />
                </Field>
            ))}
        </div>
    );
}
