import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import CodeInput from './index';

describe('CodeInput', () => {
    it('keeps only allowed characters, up to the length, and reports the complete code once', () => {
        const onValueChange = vi.fn();
        const onComplete = vi.fn();
        render(<CodeInput aria-label="Code" length={4} onValueChange={onValueChange} onComplete={onComplete} />);
        const input = screen.getByRole('textbox', { name: 'Code' });
        expect(input).toHaveAttribute('autocomplete', 'one-time-code');
        expect(input).toHaveAttribute('inputmode', 'numeric');
        fireEvent.change(input, { target: { value: '1a2-34567' } });
        expect(onValueChange).toHaveBeenLastCalledWith('1234');
        expect(onComplete).toHaveBeenCalledExactlyOnceWith('1234');
        // A box per character, showing it.
        expect(input.parentElement?.querySelectorAll('span[aria-hidden]')).toHaveLength(4);
        expect(input.parentElement).toHaveTextContent('1234');
    });

    it.each(['123-456', '123 456'])('takes a code pasted as %s whole, and reports it complete', async (pasted) => {
        const onComplete = vi.fn();
        render(<CodeInput aria-label="Code" onComplete={onComplete} />);
        const input = screen.getByRole('textbox', { name: 'Code' });
        const user = userEvent.setup();
        await user.click(input);
        await user.paste(pasted);
        expect(input).toHaveValue('123456');
        expect(onComplete).toHaveBeenCalledExactlyOnceWith('123456');
    });

    it.each(['١٢٣٤٥٦', '۱۲۳۴۵۶', '१२३४५६', '１２３４５６'])(
        'takes a code in any script’s digits, as ASCII: %s',
        (typed) => {
            const onComplete = vi.fn();
            render(<CodeInput aria-label="Code" onComplete={onComplete} />);
            fireEvent.change(screen.getByRole('textbox', { name: 'Code' }), { target: { value: typed } });
            expect(onComplete).toHaveBeenCalledExactlyOnceWith('123456');
        },
    );

    it('reports a change only when the code changes', async () => {
        const onValueChange = vi.fn();
        render(<CodeInput aria-label="Code" length={4} defaultValue="12" onValueChange={onValueChange} />);
        const input = screen.getByRole('textbox', { name: 'Code' });
        const user = userEvent.setup();
        await user.click(input);
        await user.keyboard('a-');
        expect(onValueChange).not.toHaveBeenCalled();
        await user.keyboard('3456');
        expect(onValueChange.mock.calls).toEqual([['123'], ['1234']]);
        expect(input).toHaveValue('1234');
    });

    it('asks allowed about each character: a pasted code keeps every one it allows', () => {
        const onValueChange = vi.fn();
        render(
            <CodeInput
                aria-label="Code"
                length={6}
                allowed={(c) => /[A-Z0-9]/.test(c)}
                onValueChange={onValueChange}
            />,
        );
        const input = screen.getByRole('textbox', { name: 'Code' });
        expect(input).toHaveAttribute('inputmode', 'text');
        fireEvent.change(input, { target: { value: 'AB-12c3' } });
        expect(onValueChange).toHaveBeenLastCalledWith('AB123');
    });
});
