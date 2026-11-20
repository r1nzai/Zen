import { act, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';

import LoadMore from './index';

describe('LoadMore', () => {
    let seen: (visible: boolean) => void;
    beforeEach(() => {
        vi.stubGlobal(
            'IntersectionObserver',
            class {
                watching = false;
                constructor(cb: IntersectionObserverCallback) {
                    seen = (visible) =>
                        this.watching && cb([{ isIntersecting: visible } as IntersectionObserverEntry], this as never);
                }
                observe() {
                    this.watching = true;
                }
                disconnect() {
                    this.watching = false;
                }
            },
        );
    });
    afterEach(() => vi.unstubAllGlobals());

    it('loads when pressed, and when it comes into view', () => {
        const onLoadMore = vi.fn();
        render(<LoadMore hasMore onLoadMore={onLoadMore} />);
        fireEvent.click(screen.getByRole('button', { name: 'Load more' }));
        // Called with nothing: not the click event.
        expect(onLoadMore).toHaveBeenCalledExactlyOnceWith();
        act(() => seen(true));
        expect(onLoadMore).toHaveBeenCalledTimes(2);
    });

    it('shows it is loading, and asks no more meanwhile', () => {
        const onLoadMore = vi.fn();
        render(<LoadMore hasMore loading onLoadMore={onLoadMore} />);
        const button = screen.getByRole('button', { name: 'Loading more…' });
        expect(button).toBeDisabled();
        expect(button).toHaveAttribute('aria-busy', 'true');
        act(() => seen(true));
        expect(onLoadMore).not.toHaveBeenCalled();
    });

    it('after a load fails, says so and waits to be pressed, rather than asking again and again', async () => {
        let calls = 0;
        function Failing() {
            const [loading, setLoading] = useState(false);
            const [failed, setFailed] = useState(false);
            const more = () => {
                calls++;
                setLoading(true);
                setFailed(false);
                // The request fails at once.
                queueMicrotask(() => {
                    setLoading(false);
                    setFailed(true);
                });
            };
            return <LoadMore hasMore loading={loading} failed={failed} onLoadMore={more} />;
        }
        render(<Failing />);
        await act(async () => seen(true));
        // Still in view once the load has failed.
        await act(async () => seen(true));
        expect(calls).toBe(1);
        expect(screen.getByRole('status')).toHaveTextContent('Couldn’t load more.');
        fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(calls).toBe(2);
    });

    it('is gone when there is no more', () => {
        const { container } = render(<LoadMore hasMore={false} onLoadMore={() => {}} />);
        expect(container).toBeEmptyDOMElement();
    });
});
