import { Combobox, ComboboxEmpty, ComboboxList, ComboboxPopup, ComboboxSearch, ComboboxTrigger } from '@rinzai/zen';
import { useRef, useState } from 'react';

const PAYEES = [
    'Acme Energy',
    'Bluebird Books',
    'City Water',
    'Corner Bakery',
    'Daily Grocer',
    'Fern & Co',
    'Harbour Gym',
    'Metro Transit',
    'Northside Pharmacy',
    'Oak Street Rent',
    'Paperleaf Cafe',
    'Riverside Clinic',
    'Summit Internet',
    'Westgate Cinema',
];

/** Stands in for a request to your server, which does the searching. */
function searchPayees(query: string): Promise<string[]> {
    const q = query.toLowerCase();
    return new Promise((resolve) => setTimeout(() => resolve(PAYEES.filter((p) => p.toLowerCase().includes(q))), 400));
}

/** Items searched on a server as you type (onQueryChange), shown as they come (filter), with "Searching…" meanwhile. */
export default function ServerSearch() {
    const [payee, setPayee] = useState<string | null>(null);
    const [query, setQuery] = useState('');
    const [found, setFound] = useState<string[]>([]);
    const [searching, setSearching] = useState(false);
    // Only the latest search's answer is shown.
    const latest = useRef('');

    const search = (next: string) => {
        setQuery(next);
        latest.current = next;
        if (!next) {
            setFound([]);
            setSearching(false);
            return;
        }
        setSearching(true);
        void searchPayees(next).then((payees) => {
            if (latest.current !== next) return;
            setFound(payees);
            setSearching(false);
        });
    };

    return (
        <Combobox
            items={found}
            filter={() => true}
            onQueryChange={search}
            selectedItems={payee ? [payee] : []}
            value={payee}
            onValueChange={setPayee}
        >
            <ComboboxTrigger aria-label="Payee" placeholder="Find a payee" className="w-72" />
            <ComboboxPopup>
                <ComboboxSearch placeholder="Type a name" />
                <ComboboxList>
                    <ComboboxEmpty>
                        {searching ? 'Searching…' : query ? 'No payee by that name' : 'Type to search'}
                    </ComboboxEmpty>
                </ComboboxList>
            </ComboboxPopup>
        </Combobox>
    );
}
