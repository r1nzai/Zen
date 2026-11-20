import { DatePicker, type DateString } from '@rinzai/zen';
import { useState } from 'react';

/** Opens on the chosen date, ready for the keyboard; picking a day closes it. With onClear, it can be emptied. */
export default function Default() {
    const [date, setDate] = useState<DateString | null>('2026-09-30');
    return (
        <DatePicker
            aria-label="Due date"
            value={date}
            onValueChange={setDate}
            clearable
            locale="en-IN"
            className="w-56"
        />
    );
}
