import { useMessages } from '@zen/locale-provider';
import { cx } from '@zen/utils/cx';
import { runs } from '@zen/utils/runs';
import { useSeen } from '@zen/utils/useSeen';
import { ComponentProps, useId, useRef } from 'react';

/**
 * A small line of how a number has moved (a balance over a month, spending by
 * week), with no axes: for beside a figure in a Stat or a table row. It takes
 * its size from className (e.g. h-8 w-24) and draws itself in.
 */
export default function Sparkline({ values, area = true, tone = 'default', className, ref, ...rest }: SparklineProps) {
    const m = useMessages();
    const gradient = useId();
    const svg = useRef<SVGSVGElement>(null);
    const seen = useSeen(svg);
    // A value that isn't a number is a gap in the line, as in Chart.
    const numbers = values.filter(Number.isFinite);
    if (numbers.length < 2) return null;
    const min = Math.min(...numbers);
    const max = Math.max(...numbers);
    const span = max - min || 1;
    // In a 100×40 box, inset so the 2px line isn't cut at the top and bottom.
    const lines = runs(
        values.map((v, i) =>
            Number.isFinite(v) ? ([(i / (values.length - 1)) * 100, 38 - ((v - min) / span) * 36] as const) : null,
        ),
    );
    const path = (run: (typeof lines)[number]) =>
        run.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(2)},${y.toFixed(2)}`).join('');
    const line = lines.map(path).join('');
    const fill = lines.map((run) => `${path(run)}L${run[run.length - 1][0]},40L${run[0][0]},40Z`).join('');
    const color =
        tone === 'default'
            ? 'var(--color-primary)'
            : tone === 'negative'
              ? 'var(--color-destructive)'
              : 'var(--color-muted-foreground)';
    const first = numbers[0];
    const last = numbers[numbers.length - 1];
    return (
        <svg
            ref={(node) => {
                svg.current = node;
                if (typeof ref === 'function') return ref(node);
                if (ref) ref.current = node;
            }}
            data-zen-unseen={seen ? undefined : ''}
            role="img"
            aria-label={m.fromTo(String(first), String(last))}
            viewBox="0 0 100 40"
            preserveAspectRatio="none"
            // min-w-0: a flex item's minimum would be its height at the viewBox's ratio, so in a narrow row it
            // would overflow and be cut off rather than shrink.
            className={cx('zen__sparkline h-8 w-24 min-w-0 overflow-visible', className)}
            style={{ color }}
            {...rest}
        >
            {area && (
                <>
                    <defs>
                        <linearGradient id={gradient} x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0" stopColor="currentColor" stopOpacity="0.25" />
                            <stop offset="1" stopColor="currentColor" stopOpacity="0" />
                        </linearGradient>
                    </defs>
                    <path className="zen__chart-fade" d={fill} fill={`url(#${gradient})`} />
                </>
            )}
            <path
                className="zen__sparkline-draw"
                d={line}
                fill="none"
                stroke="currentColor"
                strokeWidth={2}
                strokeLinecap="round"
                strokeLinejoin="round"
                vectorEffect="non-scaling-stroke"
            />
        </svg>
    );
}

export interface SparklineProps extends Omit<ComponentProps<'svg'>, 'values'> {
    /** A value that isn't a number (NaN, Infinity) is a gap in the line. */
    values: number[];
    /** A soft fill under the line. */
    area?: boolean;
    /** The accent (`primary`), red (`negative`), or grey (`muted`). */
    tone?: 'default' | 'negative' | 'muted';
}
