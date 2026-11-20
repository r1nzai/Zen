import { type Month, MonthPicker } from '@rinzai/zen';
import { useState } from 'react';

export default function Default() {
    const [month, setMonth] = useState<Month | null>('2026-09');
    return <MonthPicker aria-label="Month" value={month} onValueChange={setMonth} locale="en-IN" className="w-48" />;
}
