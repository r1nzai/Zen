import { render, screen } from '@testing-library/react';

import Sparkline from './index';

describe('Sparkline', () => {
    it('draws the values from left to right, low to high, and says how they moved', () => {
        render(<Sparkline values={[10, 30, 20]} />);
        const svg = screen.getByRole('img', { name: 'From 10 to 20' });
        const line = svg.querySelector('path.zen__sparkline-draw')!;
        expect(line.getAttribute('d')).toBe('M0.00,38.00L50.00,2.00L100.00,20.00');
    });

    it('leaves a gap for a value that isn’t a number, as Chart does', () => {
        render(<Sparkline values={[10, NaN, 30, 20, Infinity]} />);
        const svg = screen.getByRole('img', { name: 'From 10 to 20' });
        expect(svg.querySelector('path.zen__sparkline-draw')!.getAttribute('d')).toBe(
            'M0.00,38.00M50.00,2.00L75.00,20.00',
        );
        expect(svg.innerHTML).not.toContain('NaN');
    });

    it('draws nothing for fewer than two numbers', () => {
        const { container } = render(<Sparkline values={[NaN, 5, NaN]} />);
        expect(container).toBeEmptyDOMElement();
    });

    it('draws nothing for fewer than two values, and a flat line for equal ones', () => {
        const { container, rerender } = render(<Sparkline values={[5]} />);
        expect(container).toBeEmptyDOMElement();
        rerender(<Sparkline values={[5, 5]} area={false} />);
        expect(container.querySelectorAll('path')).toHaveLength(1);
    });
});
