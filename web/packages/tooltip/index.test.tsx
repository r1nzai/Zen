import { act, fireEvent, render, screen } from '@testing-library/react';

import Tooltip, { TooltipContent, TooltipTrigger } from './index';

function Example() {
    return (
        <Tooltip>
            <TooltipTrigger>Beta</TooltipTrigger>
            <TooltipContent>Still in preview</TooltipContent>
        </Tooltip>
    );
}

const tip = () => screen.getByRole('tooltip', { hidden: true });
const trigger = () => screen.getByRole('button', { name: 'Beta' });

describe('Tooltip', () => {
    beforeEach(() => vi.clearAllMocks());

    it('describes its trigger, as a manual popover anchored to it', () => {
        render(<Example />);
        expect(trigger()).toHaveAttribute('aria-describedby', tip().id);
        expect(trigger()).toHaveAccessibleDescription('Still in preview');
        expect(tip()).toHaveAttribute('popover', 'manual');
        expect(trigger().style.getPropertyValue('anchor-name')).toBe(`--${tip().id}`);
    });

    it('can sit beside its trigger, centred on it', () => {
        render(
            <Tooltip>
                <TooltipTrigger>Beta</TooltipTrigger>
                <TooltipContent side="beside">Still in preview</TooltipContent>
            </Tooltip>,
        );
        expect(tip()).toHaveAttribute('data-zen-beside');
        expect(tip().style.getPropertyValue('position-area')).toBe('inline-end');
        expect(tip().style.getPropertyValue('align-self')).toBe('anchor-center');
    });

    it("asChild keeps the child's own handlers", () => {
        const onPointerEnter = vi.fn();
        render(
            <Tooltip>
                <TooltipTrigger asChild>
                    <a href="#x" onPointerEnter={onPointerEnter}>
                        Link
                    </a>
                </TooltipTrigger>
                <TooltipContent>Hint</TooltipContent>
            </Tooltip>,
        );
        fireEvent.pointerEnter(screen.getByRole('link'), { pointerType: 'mouse' });
        expect(onPointerEnter).toHaveBeenCalled();
    });
});

/** What the pointer, the keys and the page do to the one tooltip, by what's asked of the browser. */
describe('the page has one tooltip', () => {
    /** The names showing, kept by the popovers as the browser would. */
    let showing: Set<string>;
    const names = ['Copy', 'Paste', 'Cut'];
    const wait = (ms: number) =>
        act(() => {
            vi.advanceTimersByTime(ms);
        });
    const button = (name: string) => screen.getByRole('button', { name });
    const enter = (name: string, init = {}) =>
        fireEvent.pointerEnter(button(name), { pointerType: 'mouse', clientX: 0, clientY: 0, ...init });
    const leave = (name: string) => fireEvent.pointerLeave(button(name), { pointerType: 'mouse' });
    const move = (name: string, clientX: number) =>
        fireEvent.pointerMove(button(name), { pointerType: 'mouse', clientX, clientY: 0 });
    const rest = (name: string) => {
        enter(name);
        wait(400);
        expect([...showing]).toEqual([`${name} it`]);
    };
    /** Focus as the keyboard gives it: jsdom has no :focus-visible of its own to go by. */
    const tabTo = (name: string) => act(() => button(name).focus());

    beforeEach(() => {
        vi.useFakeTimers();
        showing = new Set();
        vi.spyOn(HTMLElement.prototype, 'showPopover').mockImplementation(function (this: HTMLElement) {
            showing.add(this.textContent);
        });
        vi.spyOn(HTMLElement.prototype, 'hidePopover').mockImplementation(function (this: HTMLElement) {
            showing.delete(this.textContent);
        });
        render(
            <>
                {names.map((name) => (
                    <Tooltip key={name}>
                        <TooltipTrigger>{name}</TooltipTrigger>
                        <TooltipContent>{name} it</TooltipContent>
                    </Tooltip>
                ))}
            </>,
        );
    });
    afterEach(() => {
        vi.runOnlyPendingTimers();
        vi.useRealTimers();
    });

    it('crossing the row shows nothing', () => {
        for (const name of names) {
            enter(name);
            wait(150);
            leave(name);
        }
        wait(1000);
        expect(HTMLElement.prototype.showPopover).not.toHaveBeenCalled();
    });

    it('opens once the pointer rests, a tremble aside', () => {
        enter('Copy');
        wait(390);
        move('Copy', 20);
        wait(390);
        move('Copy', 21);
        expect(showing.size).toBe(0);
        wait(10);
        expect([...showing]).toEqual(['Copy it']);
    });

    it('moves on at once, one at a time', () => {
        rest('Copy');
        for (const [from, to] of [
            ['Copy', 'Paste'],
            ['Paste', 'Cut'],
            ['Cut', 'Copy'],
        ]) {
            leave(from);
            wait(50);
            expect([...showing]).toEqual([`${from} it`]);
            enter(to);
            expect([...showing]).toEqual([`${to} it`]);
        }
    });

    it('for a while after it closes, another opens at once', () => {
        rest('Copy');
        leave('Copy');
        wait(100);
        expect(showing.size).toBe(0);
        wait(150);
        enter('Cut');
        expect([...showing]).toEqual(['Cut it']);
        leave('Cut');
        wait(310);
        enter('Copy');
        expect(showing.size).toBe(0);
    });

    it('stays while the pointer is on it', () => {
        rest('Copy');
        const panel = screen.getByText('Copy it').parentElement!;
        leave('Copy');
        fireEvent.pointerEnter(panel, { pointerType: 'mouse' });
        wait(1000);
        expect(showing.size).toBe(1);
        fireEvent.pointerLeave(panel, { pointerType: 'mouse' });
        wait(100);
        expect(showing.size).toBe(0);
    });

    it('a click closes it until the pointer comes back', () => {
        rest('Copy');
        fireEvent.pointerDown(button('Copy'));
        expect(showing.size).toBe(0);
        move('Copy', 10);
        wait(1000);
        expect(showing.size).toBe(0);
        leave('Copy');
        rest('Copy');
    });

    it('Escape closes it wherever the focus is', () => {
        rest('Copy');
        fireEvent.keyDown(document.body, { key: 'Escape' });
        expect(showing.size).toBe(0);
        move('Copy', 10);
        wait(1000);
        expect(showing.size).toBe(0);
    });

    it('scrolling its trigger away closes it', () => {
        rest('Copy');
        // One that moves nothing closes nothing.
        fireEvent.wheel(document.body);
        fireEvent.scroll(document);
        expect(showing.size).toBe(1);
        vi.spyOn(button('Copy'), 'getBoundingClientRect').mockReturnValue(new DOMRect(0, -40, 10, 10));
        fireEvent.scroll(document);
        expect(showing.size).toBe(0);
    });

    it('closes as the window loses the focus, and as a menu opens', () => {
        rest('Copy');
        fireEvent.blur(window);
        expect(showing.size).toBe(0);
        leave('Copy');
        rest('Paste');
        const menu = document.body.appendChild(document.createElement('div'));
        menu.popover = 'auto';
        Object.defineProperty(menu, 'popover', { value: 'auto' });
        fireEvent(menu, Object.assign(new Event('beforetoggle'), { newState: 'open' }));
        expect(showing.size).toBe(0);
        menu.remove();
    });

    it("doesn't open on a trigger whose menu is open, for touch, or while dragging", () => {
        button('Copy').setAttribute('data-popup-open', 'true');
        enter('Copy');
        wait(1000);
        leave('Copy');
        enter('Paste', { pointerType: 'touch' });
        wait(1000);
        leave('Paste');
        enter('Cut', { buttons: 1 });
        wait(1000);
        expect(HTMLElement.prototype.showPopover).not.toHaveBeenCalled();
    });

    it('keyboard focus shows it at once, and moves it on', () => {
        fireEvent.keyDown(document.body, { key: 'Tab' });
        tabTo('Copy');
        expect([...showing]).toEqual(['Copy it']);
        tabTo('Paste');
        expect([...showing]).toEqual(['Paste it']);
        act(() => button('Paste').blur());
        expect(showing.size).toBe(0);
    });
});

it('goes with its trigger, and its delay can be set', () => {
    vi.useFakeTimers();
    const { rerender } = render(
        <Tooltip openDelay={0}>
            <TooltipTrigger>Beta</TooltipTrigger>
            <TooltipContent>Still in preview</TooltipContent>
        </Tooltip>,
    );
    const panel = tip();
    const [shows, hides] = [vi.spyOn(panel, 'showPopover'), vi.spyOn(panel, 'hidePopover')];
    fireEvent.pointerEnter(trigger(), { pointerType: 'mouse' });
    expect(shows).toHaveBeenCalled();
    hides.mockClear();
    rerender(
        <Tooltip openDelay={0}>
            <TooltipContent>Still in preview</TooltipContent>
        </Tooltip>,
    );
    expect(hides).toHaveBeenCalled();
    vi.useRealTimers();
});
