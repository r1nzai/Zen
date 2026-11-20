import { fireEvent, render, screen } from '@testing-library/react';

import TagInput from './index';

describe('TagInput', () => {
    const setup = (props: Partial<Parameters<typeof TagInput>[0]> = {}) => {
        const onValueChange = vi.fn();
        render(<TagInput aria-label="Labels" defaultValue={['food']} onValueChange={onValueChange} {...props} />);
        return { input: screen.getByRole('textbox', { name: 'Labels' }), onValueChange };
    };

    it('adds a value on Enter or comma, trimmed and once', () => {
        const { input, onValueChange } = setup();
        fireEvent.change(input, { target: { value: ' rent ' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        fireEvent.change(input, { target: { value: 'food' } });
        fireEvent.keyDown(input, { key: ',' });
        expect(onValueChange.mock.calls).toEqual([[['food', 'rent']]]);
        expect(screen.getByText('rent')).toBeInTheDocument();
    });

    it('scrolls only the tags, under a typing line that stays in view', () => {
        const { input } = setup();
        const tags = screen.getByText('food').parentElement!;
        expect(tags).toHaveClass('overflow-y-auto');
        expect(tags).not.toContainElement(input);
        vi.spyOn(tags, 'scrollHeight', 'get').mockReturnValue(300);
        input.focus();
        fireEvent.change(input, { target: { value: 'rent' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(tags.scrollTop).toBe(300);
    });

    it('adds each of a pasted list', () => {
        const { input, onValueChange } = setup();
        fireEvent.paste(input, { clipboardData: { getData: () => 'a, b\nc' } });
        expect(onValueChange).toHaveBeenLastCalledWith(['food', 'a', 'b', 'c']);
    });

    it('takes the last back with Backspace, and removes one with its button', () => {
        const { input, onValueChange } = setup({ defaultValue: ['food', 'rent'] });
        fireEvent.keyDown(input, { key: 'Backspace' });
        expect(onValueChange).toHaveBeenLastCalledWith(['food']);
        expect(input).toHaveValue('rent');
        fireEvent.click(screen.getByRole('button', { name: 'Remove food' }));
        expect(onValueChange).toHaveBeenLastCalledWith([]);
    });

    it('skips what validate refuses', () => {
        const { input, onValueChange } = setup({ validate: (e) => e.includes('@') });
        fireEvent.change(input, { target: { value: 'nope' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onValueChange).not.toHaveBeenCalled();
    });

    it.each([
        ['Enter', (input: HTMLElement) => fireEvent.keyDown(input, { key: 'Enter' })],
        ['a comma', (input: HTMLElement) => fireEvent.keyDown(input, { key: ',' })],
        ['leaving the field', (input: HTMLElement) => fireEvent.blur(input)],
    ])('keeps what validate refuses on %s, to be put right', (_, commit) => {
        const { input, onValueChange } = setup({ validate: (e) => /^\S+@\S+\.\S+$/.test(e) });
        fireEvent.change(input, { target: { value: 'ann@example' } });
        commit(input);
        expect(input).toHaveValue('ann@example');
        expect(onValueChange).not.toHaveBeenCalled();
        fireEvent.change(input, { target: { value: 'ann@example.com' } });
        commit(input);
        expect(input).toHaveValue('');
        expect(onValueChange).toHaveBeenLastCalledWith(['food', 'ann@example.com']);
    });

    it('adds what it may of a pasted list, and keeps what validate refuses in the field', () => {
        const { input, onValueChange } = setup({ validate: (e) => e.includes('@') });
        fireEvent.paste(input, { clipboardData: { getData: () => 'a@x.co, nope\nb@x.co, never' } });
        expect(onValueChange).toHaveBeenLastCalledWith(['food', 'a@x.co', 'b@x.co']);
        expect(input).toHaveValue('nope, never');
        // Put right, each goes in.
        fireEvent.change(input, { target: { value: 'nope@x.co, never@x.co' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onValueChange).toHaveBeenLastCalledWith(['food', 'a@x.co', 'b@x.co', 'nope@x.co', 'never@x.co']);
        expect(input).toHaveValue('');
    });

    it('hands focus from a removed × to the next, else the one before, else the field', () => {
        const { input } = setup({ defaultValue: ['a', 'b', 'c'] });
        const press = (name: string) => {
            const button = screen.getByRole('button', { name });
            button.focus();
            fireEvent.click(button);
        };
        press('Remove b');
        expect(screen.getByRole('button', { name: 'Remove c' })).toHaveFocus();
        press('Remove c');
        expect(screen.getByRole('button', { name: 'Remove a' })).toHaveFocus();
        press('Remove a');
        expect(input).toHaveFocus();
    });
});
