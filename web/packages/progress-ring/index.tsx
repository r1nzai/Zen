import { cx } from '@zen/utils/cx';
import { ComponentProps, CSSProperties, ReactNode, useState } from 'react';

/**
 * Circular progress, 0–1, with optional content in the middle. Reaching 1
 * while shown sends out a ring of glow, once.
 */
export default function ProgressRing({
    value,
    size = 84,
    stroke = 7,
    label,
    children,
    className,
    ...rest
}: ProgressRingProps) {
    const r = (size - stroke) / 2;
    const c = 2 * Math.PI * r;
    // 6px on the default ring and larger, in proportion on a smaller one, so it's gone before it
    // fills the corners of the ring's square.
    const glow = Math.min(size, 84) / 14;
    const v = Number.isNaN(value) ? 0 : Math.min(Math.max(value, 0), 1);
    const [prev, setPrev] = useState(v);
    const [bursts, setBursts] = useState(0);
    if (v !== prev) {
        setPrev(v);
        if (prev < 1 && v === 1) setBursts(bursts + 1);
    }
    return (
        <div
            {...rest}
            role="progressbar"
            aria-label={label}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(v * 100)}
            className={cx('zen__progress-ring relative grid shrink-0 place-items-center', className)}
            style={{ width: size, height: size }}
        >
            <svg
                width={size}
                height={size}
                viewBox={`0 0 ${size} ${size}`}
                className="-rotate-90 overflow-visible"
                aria-hidden
            >
                <circle
                    cx={size / 2}
                    cy={size / 2}
                    r={r}
                    fill="none"
                    strokeWidth={stroke}
                    className="stroke-tint/[0.07]"
                />
                <circle
                    cx={size / 2}
                    cy={size / 2}
                    r={r}
                    fill="none"
                    strokeWidth={stroke}
                    strokeLinecap="round"
                    strokeDasharray={c}
                    strokeDashoffset={c * (1 - v)}
                    style={{ '--ring-glow': `${glow}px` } as CSSProperties}
                    className="zen__progress-ring-arc stroke-primary [filter:drop-shadow(0_0_var(--ring-glow)_oklch(var(--glow)/calc(0.45*var(--glow-k))))] transition-[stroke-dashoffset] duration-700 ease-out"
                />
            </svg>
            {bursts > 0 && (
                // Keyed so a second goal reached plays it again.
                <span
                    key={bursts}
                    aria-hidden
                    className="zen__ring-burst border-primary pointer-events-none absolute inset-0 rounded-full"
                    style={{ borderWidth: stroke }}
                />
            )}
            <div className="absolute inset-0 grid place-items-center text-center">{children}</div>
        </div>
    );
}

/** Other props (data-*, an id) go on the progressbar. */
export interface ProgressRingProps extends ComponentProps<'div'> {
    /** Progress from 0 to 1; values outside are clamped, and NaN (0 of 0) is empty. */
    value: number;
    size?: number;
    stroke?: number;
    /** Accessible name, e.g. "Savings goal". */
    label: string;
    children?: ReactNode;
    className?: string;
}
