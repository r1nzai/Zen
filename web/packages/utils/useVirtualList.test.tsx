import { act, render } from '@testing-library/react';
import { useRef } from 'react';

import { useVirtualColumns, useVirtualList } from './useVirtualList';

function List({
    count,
    offset,
    keep,
    onRender,
}: {
    count: number;
    offset?: number;
    keep?: number;
    onRender: (r: ReturnType<typeof useVirtualList>) => void;
}) {
    const ref = useRef<HTMLDivElement>(null);
    const rows = useVirtualList({ count, itemHeight: 20, scrollRef: ref, overscan: 2, offset, keep });
    onRender(rows);
    return (
        <div ref={ref} data-testid="scroller">
            {rows.items.map((r) => (
                <div key={r.index}>{r.index}</div>
            ))}
        </div>
    );
}

/** jsdom has no layout: give the scroller a height and scroll position. */
function size(el: HTMLElement, height: number, scrollTop = 0) {
    Object.defineProperty(el, 'clientHeight', { configurable: true, value: height });
    Object.defineProperty(el, 'scrollTop', { configurable: true, writable: true, value: scrollTop });
}

describe('useVirtualList', () => {
    it('before measuring, renders a first page of ten rows plus overscan', () => {
        let rows!: ReturnType<typeof useVirtualList>;
        render(<List count={1000} onRender={(r) => (rows = r)} />);
        expect(rows.items.map((r) => r.index)).toEqual([...Array(12).keys()]);
        expect(rows.totalSize).toBe(20_000);
    });

    it('renders only the rows in view (plus overscan) as it scrolls', () => {
        let rows!: ReturnType<typeof useVirtualList>;
        const { getByTestId } = render(<List count={1000} onRender={(r) => (rows = r)} />);
        const scroller = getByTestId('scroller');
        // 100px tall, scrolled to row 50.
        size(scroller, 100, 1000);
        act(() => {
            scroller.dispatchEvent(new Event('scroll'));
        });
        expect(rows.items[0]).toEqual({ index: 48, start: 960, size: 20 });
        expect(rows.items.at(-1)?.index).toBe(56);
    });

    it('allows for what scrolls above the list, such as a page header', () => {
        let rows!: ReturnType<typeof useVirtualList>;
        const { getByTestId } = render(<List count={1000} offset={400} onRender={(r) => (rows = r)} />);
        const scroller = getByTestId('scroller');
        // A 400px header, then 1000px further: row 50 at the top.
        size(scroller, 100, 1400);
        act(() => {
            scroller.dispatchEvent(new Event('scroll'));
        });
        expect(rows.items[0]).toEqual({ index: 48, start: 960, size: 20 });
        expect(rows.items.at(-1)?.index).toBe(56);
    });

    it('never goes past the ends', () => {
        let rows!: ReturnType<typeof useVirtualList>;
        render(<List count={3} onRender={(r) => (rows = r)} />);
        expect(rows.items.map((r) => r.index)).toEqual([0, 1, 2]);
    });

    it('reports the space above and below the rendered rows', () => {
        let rows!: ReturnType<typeof useVirtualList>;
        const { getByTestId } = render(<List count={1000} onRender={(r) => (rows = r)} />);
        const scroller = getByTestId('scroller');
        size(scroller, 100, 1000);
        act(() => {
            scroller.dispatchEvent(new Event('scroll'));
        });
        expect(rows.paddingTop).toBe(48 * 20);
        expect(rows.paddingBottom).toBe(rows.totalSize - 57 * 20);
    });

    it('keeps a row rendered out of view, and the rows between', () => {
        let rows!: ReturnType<typeof useVirtualList>;
        const { getByTestId, rerender } = render(<List count={1000} keep={3} onRender={(r) => (rows = r)} />);
        const scroller = getByTestId('scroller');
        size(scroller, 100, 1000);
        act(() => {
            scroller.dispatchEvent(new Event('scroll'));
        });
        expect(rows.items.map((r) => r.index)).toEqual([...Array(57).keys()].slice(3));
        expect(rows.paddingTop).toBe(60);
        rerender(<List count={1000} onRender={(r) => (rows = r)} />);
        expect(rows.items[0].index).toBe(48);
    });
});

function Columns({
    count,
    offset,
    keep,
    onRender,
}: {
    count: number;
    offset?: number;
    keep?: number;
    onRender: (c: ReturnType<typeof useVirtualColumns>) => void;
}) {
    const ref = useRef<HTMLDivElement>(null);
    const columns = useVirtualColumns({ count, itemWidth: 100, scrollRef: ref, overscan: 1, offset, keep });
    onRender(columns);
    return <div ref={ref} data-testid="scroller" />;
}

/** jsdom has no layout: give the scroller a width and scroll position. */
function across(el: HTMLElement, width: number, scrollLeft = 0) {
    Object.defineProperty(el, 'clientWidth', { configurable: true, value: width });
    Object.defineProperty(el, 'scrollLeft', { configurable: true, writable: true, value: scrollLeft });
    act(() => {
        el.dispatchEvent(new Event('scroll'));
    });
}

describe('useVirtualColumns', () => {
    it('before measuring, renders ten columns plus overscan', () => {
        let columns!: ReturnType<typeof useVirtualColumns>;
        render(<Columns count={360} onRender={(c) => (columns = c)} />);
        expect(columns.items.map((c) => c.index)).toEqual([...Array(11).keys()]);
        expect(columns.totalSize).toBe(36_000);
        expect(columns.paddingEnd).toBe(36_000 - 1100);
    });

    it('renders only the columns in view (plus overscan) as it scrolls sideways', () => {
        let columns!: ReturnType<typeof useVirtualColumns>;
        const { getByTestId } = render(<Columns count={360} onRender={(c) => (columns = c)} />);
        // 400px wide, scrolled to column 50.
        across(getByTestId('scroller'), 400, 5000);
        expect(columns.items.map((c) => c.index)).toEqual([49, 50, 51, 52, 53, 54]);
        expect(columns.items[0]).toEqual({ index: 49, start: 4900, size: 100 });
        expect(columns.paddingStart).toBe(4900);
        expect(columns.paddingEnd).toBe(36_000 - 5500);
    });

    it('allows for what comes before the columns, such as a sticky first column', () => {
        let columns!: ReturnType<typeof useVirtualColumns>;
        const { getByTestId } = render(<Columns count={360} offset={200} onRender={(c) => (columns = c)} />);
        // Scrolled 5000px: the columns from 4800px into the list are at the scroller's left edge, under the first column.
        across(getByTestId('scroller'), 400, 5000);
        expect(columns.items.map((c) => c.index)).toEqual([47, 48, 49, 50, 51, 52]);
        // Item offsets stay from the list's start, not the scroller's.
        expect(columns.items[0].start).toBe(4700);
        expect(columns.paddingStart).toBe(4700);
    });

    it('reads a right-to-left scroll, which runs negative', () => {
        let columns!: ReturnType<typeof useVirtualColumns>;
        const { getByTestId } = render(<Columns count={360} onRender={(c) => (columns = c)} />);
        across(getByTestId('scroller'), 400, -5000);
        expect(columns.items[0].index).toBe(49);
    });

    it('keeps a column rendered out of view, and the columns between', () => {
        let columns!: ReturnType<typeof useVirtualColumns>;
        const { getByTestId } = render(<Columns count={360} keep={45} onRender={(c) => (columns = c)} />);
        across(getByTestId('scroller'), 400, 5000);
        expect(columns.items[0].index).toBe(45);
        expect(columns.paddingStart).toBe(4500);
    });

    it('keeps the full width when the view is before the columns', () => {
        let columns!: ReturnType<typeof useVirtualColumns>;
        const { getByTestId } = render(<Columns count={20} offset={1000} onRender={(c) => (columns = c)} />);
        across(getByTestId('scroller'), 400, 0);
        expect(columns.items).toEqual([]);
        expect(columns.paddingStart + columns.paddingEnd).toBe(2000);
    });
});
