import { act, fireEvent, render, screen } from '@testing-library/react';
import LocaleProvider from '@zen/locale-provider';
import { useState } from 'react';

import Combobox, {
    ComboboxCreate,
    ComboboxEmpty,
    ComboboxItem,
    ComboboxList,
    ComboboxPopup,
    ComboboxSearch,
    ComboboxTrigger,
} from './index';

interface Account {
    id: string;
    name: string;
}
const ACCOUNTS: Account[] = [
    { id: 'chk', name: 'Checking' },
    { id: 'sav', name: 'Savings' },
    { id: 'crd', name: 'Credit card' },
];

function Single({ disabled = false }: { disabled?: boolean }) {
    const [value, setValue] = useState<string | null>(null);
    return (
        <Combobox
            items={ACCOUNTS}
            itemKey={(a) => a.id}
            itemText={(a) => a.name}
            value={value}
            onValueChange={setValue}
        >
            <ComboboxTrigger placeholder="Pick an account" disabled={disabled} />
            <ComboboxPopup>
                <ComboboxSearch />
                <ComboboxList<Account>
                    renderItem={(a) => (
                        <ComboboxItem item={a}>
                            <b>{a.name}</b> ({a.id})
                        </ComboboxItem>
                    )}
                >
                    <ComboboxEmpty>Nothing like that</ComboboxEmpty>
                </ComboboxList>
            </ComboboxPopup>
        </Combobox>
    );
}

function Multi({ onCreate = () => {} }: { onCreate?: (text: string) => void }) {
    const [value, setValue] = useState<string[]>(['sav']);
    return (
        <Combobox
            multiple
            items={ACCOUNTS}
            itemKey={(a) => a.id}
            itemText={(a) => a.name}
            value={value}
            onValueChange={setValue}
        >
            <ComboboxTrigger placeholder="None" />
            <ComboboxPopup>
                <ComboboxSearch />
                <ComboboxList>
                    <ComboboxCreate onCreate={onCreate} />
                </ComboboxList>
            </ComboboxPopup>
        </Combobox>
    );
}

const field = () => screen.getByRole('combobox');
const search = () => screen.getByRole('textbox', { name: 'Search options', hidden: true });
const option = (name: RegExp) => screen.getByRole('option', { name, hidden: true });

describe('Combobox', () => {
    it('is a focusable field that Enter opens, focusing the search', () => {
        render(<Single />);
        expect(field()).toHaveAttribute('tabindex', '0');
        expect(field()).toHaveTextContent('Pick an account');
        fireEvent.keyDown(field(), { key: 'Enter' });
        expect(field()).toHaveAttribute('aria-expanded', 'true');
        expect(search()).toHaveFocus();
    });

    it('arrow keys move through the matches, wrapping; Enter chooses and closes (single)', () => {
        render(<Single />);
        fireEvent.keyDown(field(), { key: 'ArrowDown' });
        fireEvent.keyDown(search(), { key: 'ArrowDown' });
        expect(search()).toHaveAttribute('aria-activedescendant', expect.stringMatching(/chk$/));
        fireEvent.keyDown(search(), { key: 'ArrowUp' });
        expect(search()).toHaveAttribute('aria-activedescendant', expect.stringMatching(/crd$/));
        fireEvent.keyDown(search(), { key: 'Enter' });
        expect(field()).toHaveTextContent('Credit card');
        expect(field()).toHaveAttribute('aria-expanded', 'false');
    });

    it('typing filters; no matches shows the empty row', () => {
        render(<Single />);
        fireEvent.keyDown(field(), { key: 'Enter' });
        fireEvent.change(search(), { target: { value: 'sav' } });
        expect(screen.getAllByRole('option', { hidden: true })).toHaveLength(1);
        fireEvent.change(search(), { target: { value: 'zzz' } });
        expect(screen.getByText('Nothing like that')).toBeInTheDocument();
    });

    it("finds items whatever the case and accents, by the LocaleProvider's locale", () => {
        const places = ['İstanbul', 'Café', 'Işık'].map((name) => ({ id: name, name }));
        const Places = () => (
            <Combobox items={places} itemKey={(p) => p.id} itemText={(p) => p.name}>
                <ComboboxTrigger />
                <ComboboxPopup>
                    <ComboboxSearch />
                    <ComboboxList />
                </ComboboxPopup>
            </Combobox>
        );
        const shown = (query: string) => {
            fireEvent.change(search(), { target: { value: query } });
            return screen.queryAllByRole('option', { hidden: true }).map((o) => o.textContent);
        };
        const { unmount } = render(<Places />);
        expect(shown('istanbul')).toEqual(['İstanbul']);
        expect(shown('cafe')).toEqual(['Café']);
        unmount();
        // In Turkish, I is the capital of a dotless ı.
        render(
            <LocaleProvider locale="tr">
                <Places />
            </LocaleProvider>,
        );
        expect(shown('ışık')).toEqual(['Işık']);
    });

    it('reads strings as themselves, without itemKey or itemText', () => {
        render(
            <Combobox items={['Lisbon', 'London']} defaultValue="London">
                <ComboboxTrigger />
                <ComboboxPopup>
                    <ComboboxSearch />
                    <ComboboxList />
                </ComboboxPopup>
            </Combobox>,
        );
        expect(field()).toHaveTextContent('London');
        fireEvent.keyDown(field(), { key: 'Enter' });
        fireEvent.change(search(), { target: { value: 'lis' } });
        expect(screen.getAllByRole('option', { hidden: true }).map((o) => o.textContent)).toEqual(['Lisbon']);
        // Any other shape says how to read it.
        const children = null;
        // @ts-expect-error itemKey and itemText are required
        void (<Combobox items={ACCOUNTS}>{children}</Combobox>);
    });

    it('says what is searched for, so the items can come from elsewhere (a server)', () => {
        const asked: string[] = [];
        function Places() {
            // null while a search is on its way.
            const [found, setFound] = useState<string[] | null>([]);
            return (
                <>
                    <Combobox
                        items={found ?? []}
                        filter={() => true}
                        onQueryChange={(query) => {
                            asked.push(query);
                            setFound(null);
                        }}
                    >
                        <ComboboxTrigger />
                        <ComboboxPopup>
                            <ComboboxSearch />
                            <ComboboxList>
                                <ComboboxEmpty>{found ? 'No places' : 'Searching…'}</ComboboxEmpty>
                            </ComboboxList>
                        </ComboboxPopup>
                    </Combobox>
                    <button type="button" onClick={() => setFound(['New York'])}>
                        Found
                    </button>
                </>
            );
        }
        render(<Places />);
        fireEvent.keyDown(field(), { key: 'Enter' });
        fireEvent.change(search(), { target: { value: 'nyc' } });
        expect(asked).toEqual(['nyc']);
        expect(screen.getByText('Searching…')).toBeInTheDocument();
        fireEvent.click(screen.getByRole('button', { name: 'Found', hidden: true }));
        expect(screen.getAllByRole('option', { hidden: true }).map((o) => o.textContent)).toEqual(['New York']);
        fireEvent.keyDown(search(), { key: 'ArrowDown' });
        fireEvent.keyDown(search(), { key: 'Enter' });
        expect(asked).toEqual(['nyc', '']);
    });

    it('says the list is empty before anything is typed, as after', () => {
        render(
            <Combobox items={[] as string[]}>
                <ComboboxTrigger />
                <ComboboxPopup>
                    <ComboboxSearch />
                    <ComboboxList>
                        <ComboboxEmpty>Type to search</ComboboxEmpty>
                    </ComboboxList>
                </ComboboxPopup>
            </Combobox>,
        );
        fireEvent.keyDown(field(), { key: 'Enter' });
        expect(screen.getByText('Type to search')).toBeInTheDocument();
    });

    it('renders your own item content, with any item shape', () => {
        render(<Single />);
        expect(option(/Checking \(chk\)/)).toBeInTheDocument();
    });

    it('multiple: choosing toggles and keeps the list open', () => {
        render(<Multi />);
        fireEvent.keyDown(field(), { key: 'Enter' });
        fireEvent.click(option(/Checking/));
        expect(option(/Checking/)).toHaveAttribute('aria-selected', 'true');
        expect(option(/Savings/)).toHaveAttribute('aria-selected', 'true');
        expect(field()).toHaveAttribute('aria-expanded', 'true');
        fireEvent.click(option(/Savings/));
        expect(option(/Savings/)).toHaveAttribute('aria-selected', 'false');
    });

    it('removing a chip does not open the list', () => {
        render(<Multi />);
        fireEvent.click(screen.getByRole('button', { name: 'Remove Savings', hidden: true }));
        expect(field()).toHaveAttribute('aria-expanded', 'false');
        expect(field()).toHaveTextContent('None');
    });

    it("Enter on a chip's × removes it, not opening the list, and the focus goes to the field", () => {
        render(<Multi />);
        const remove = screen.getByRole('button', { name: 'Remove Savings', hidden: true });
        expect(fireEvent.keyDown(remove, { key: 'Enter' })).toBe(true);
        expect(field()).toHaveAttribute('aria-expanded', 'false');
        fireEvent.click(remove);
        expect(field()).toHaveFocus();
    });

    it('Enter with no matches creates what was typed', () => {
        const onCreate = vi.fn();
        render(<Multi onCreate={onCreate} />);
        fireEvent.keyDown(field(), { key: 'Enter' });
        fireEvent.change(search(), { target: { value: 'Brokerage' } });
        expect(screen.getByRole('option', { name: 'Add Brokerage', hidden: true })).toBeInTheDocument();
        act(() => {
            fireEvent.keyDown(search(), { key: 'Enter' });
        });
        expect(onCreate).toHaveBeenCalledWith('Brokerage');
        expect(search()).toHaveValue('');
    });

    it('reopening starts with the whole list (the search is cleared on close)', () => {
        render(<Single />);
        fireEvent.keyDown(field(), { key: 'Enter' });
        fireEvent.change(search(), { target: { value: 'sav' } });
        fireEvent.keyDown(search(), { key: 'ArrowDown' });
        fireEvent.keyDown(search(), { key: 'Enter' });
        fireEvent.keyDown(field(), { key: 'Enter' });
        expect(search()).toHaveValue('');
        expect(screen.getAllByRole('option', { hidden: true })).toHaveLength(3);
    });

    it('a disabled field does not open', () => {
        render(<Single disabled />);
        expect(field()).toHaveAttribute('tabindex', '-1');
        fireEvent.click(field());
        fireEvent.keyDown(field(), { key: 'Enter' });
        expect(field()).toHaveAttribute('aria-expanded', 'false');
    });

    describe('field', () => {
        const Plain = (props: { className?: string; disabled?: boolean; value?: string | null }) => (
            <Combobox
                items={ACCOUNTS}
                itemKey={(a) => a.id}
                itemText={(a) => a.name}
                value={props.value ?? null}
                onValueChange={() => {}}
            >
                <ComboboxTrigger placeholder="Pick" className={props.className} disabled={props.disabled} />
                <ComboboxPopup>
                    <ComboboxSearch />
                    <ComboboxList />
                </ComboboxPopup>
            </Combobox>
        );

        it('inside a <label>, clicking the field does not also click the search input', () => {
            render(
                <label>
                    Account
                    <Plain />
                </label>,
            );
            const inputClicks = vi.fn();
            search().addEventListener('click', inputClicks);
            fireEvent.click(field());
            expect(inputClicks).not.toHaveBeenCalled();
        });

        it('has a default width unless given one, and can fill its container (no wrapper)', () => {
            const { container, rerender } = render(<Plain />);
            expect(field()).toHaveClass('w-56');
            rerender(<Plain className="w-full" />);
            expect(field()).toHaveClass('w-full');
            expect(field()).not.toHaveClass('w-56');
            expect(field().parentElement).toBe(container);
        });

        it('looks disabled when disabled', () => {
            render(<Plain disabled />);
            expect(field()).toHaveClass('cursor-not-allowed', 'opacity-50');
            expect(field()).toHaveAttribute('aria-disabled', 'true');
        });

        it('shows the placeholder for a chosen key it has no text for', () => {
            render(<Plain value="nope" />);
            expect(field()).toHaveTextContent('Pick');
            // Single choice too: a placeholder is styled as one, not as a chosen value.
            expect(screen.getByText('Pick')).toHaveClass(
                'text-[color:oklch(var(--muted-foreground)/var(--zen-placeholder))]',
            );
        });

        it('shows chosen items that are not in items (selectedItems), e.g. just created', () => {
            render(
                <Combobox
                    multiple
                    items={ACCOUNTS}
                    selectedItems={[{ id: 'new', name: 'Brokerage' }]}
                    itemKey={(a) => a.id}
                    itemText={(a) => a.name}
                    value={['new']}
                    onValueChange={() => {}}
                >
                    <ComboboxTrigger placeholder="None" />
                    <ComboboxPopup>
                        <ComboboxSearch />
                        <ComboboxList />
                    </ComboboxPopup>
                </Combobox>,
            );
            expect(screen.getByText('Brokerage')).toBeInTheDocument();
        });

        it('chips that don\'t fit go behind "+N", which opens them without opening the list', () => {
            vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockImplementation(function (this: HTMLElement) {
                if (this.hasAttribute('data-collapse-item')) return 80;
                if (this.hasAttribute('data-collapse-more')) return 30;
                return 0;
            });
            vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(120);
            render(
                <Combobox
                    multiple
                    items={ACCOUNTS}
                    itemKey={(a) => a.id}
                    itemText={(a) => a.name}
                    value={['chk', 'sav', 'crd']}
                    onValueChange={() => {}}
                >
                    <ComboboxTrigger placeholder="None" />
                    <ComboboxPopup>
                        <ComboboxList />
                    </ComboboxPopup>
                </Combobox>,
            );
            const more = screen.getByRole('button', { name: 'Show 2' });
            fireEvent.click(more);
            expect(field()).toHaveAttribute('aria-expanded', 'false');
            vi.restoreAllMocks();
        });

        it('multiple with nothing chosen shows the placeholder', () => {
            render(
                <Combobox
                    multiple
                    items={ACCOUNTS}
                    itemKey={(a) => a.id}
                    itemText={(a) => a.name}
                    value={[]}
                    onValueChange={() => {}}
                >
                    <ComboboxTrigger placeholder="No tags" />
                    <ComboboxPopup>
                        <ComboboxList />
                    </ComboboxPopup>
                </Combobox>,
            );
            expect(field()).toHaveTextContent('No tags');
        });
    });
});
