// Scenes drawn identically by the web and by rust/parity, to measure Zen for GPUI against the web.
import type { CSSProperties, ReactNode } from 'react';

export const SIZE = { width: 480, height: 360 };

const ok = (token: string, alpha = 1) => `oklch(var(--${token}) / ${alpha})`;

export const COLOR_TOKENS = [
    'background',
    'foreground',
    'card',
    'popover',
    'primary',
    'primary-foreground',
    'secondary',
    'muted',
    'muted-foreground',
    'accent',
    'destructive',
    'destructive-foreground',
    'border',
    'input',
    'ring',
    'glow',
    'glow-2',
    'tint',
];

const row: CSSProperties = {
    display: 'flex',
    gap: 16,
    alignItems: 'flex-start',
};

function Colors() {
    return (
        <div
            style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(6, 48px)',
                gap: 8,
            }}
        >
            {COLOR_TOKENS.map((t) => (
                <div key={t} style={{ width: 48, height: 48, background: ok(t) }} />
            ))}
        </div>
    );
}

const RADII = [
    'calc(var(--radius) - 4px)',
    'calc(var(--radius) - 2px)',
    'var(--radius)',
    'calc(var(--radius) + 2px)',
    '9999px',
];

function Borders() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={row}>
                {RADII.map((r) => (
                    <div
                        key={r}
                        style={{
                            width: 72,
                            height: 56,
                            borderRadius: r,
                            border: `1px solid ${ok('tint', 0.1)}`,
                            background: ok('tint', 0.03),
                        }}
                    />
                ))}
            </div>
            <div style={row}>
                {RADII.map((r) => (
                    <div
                        key={r}
                        style={{
                            width: 72,
                            height: 56,
                            borderRadius: r,
                            border: `2px solid ${ok('ring', 0.5)}`,
                            background: ok('primary', 0.15),
                        }}
                    />
                ))}
            </div>
        </div>
    );
}

function Shadows() {
    const box: CSSProperties = {
        width: 120,
        height: 88,
        borderRadius: 'var(--radius)',
        background: ok('card'),
    };
    return (
        <div style={{ ...row, gap: 32, paddingTop: 24 }}>
            <div style={{ ...box, boxShadow: 'var(--glass-shadow)' }} />
            <div style={{ ...box, boxShadow: 'var(--popup-shadow)' }} />
            <div
                style={{
                    ...box,
                    boxShadow:
                        'inset 0 1px 0 hsl(0 0% 100% / 0.06), 0 0 0 1px oklch(var(--glow) / 0.55), 0 0 22px -6px oklch(var(--glow) / 0.7)',
                }}
            />
        </div>
    );
}

function Gradients() {
    const box: CSSProperties = {
        width: 200,
        height: 120,
        borderRadius: 'var(--radius)',
    };
    return (
        <div style={row}>
            <div
                style={{
                    ...box,
                    background: `linear-gradient(180deg, ${ok('card', 0.82)}, ${ok('card', 0.7)})`,
                }}
            />
            <div
                style={{
                    ...box,
                    background: `linear-gradient(to bottom, oklch(1 0 0 / 0.16), transparent), ${ok('primary')}`,
                }}
            />
        </div>
    );
}

// Radial and multi-stop gradients, as Zen's glows, lights, aurora, vignette and tracks use them.
function Radial() {
    const cell = (i: number): CSSProperties => ({
        position: 'absolute',
        left: (i % 3) * 148,
        top: Math.floor(i / 3) * 116,
        width: 140,
        height: 100,
        borderRadius: 'var(--radius)',
    });
    const backgrounds = [
        `radial-gradient(120px circle at 30px 20px, ${ok('glow', 0.7)}, ${ok('glow-2', 0.2)} 40%, transparent 65%)`,
        `radial-gradient(60px circle at center, ${ok('glow', 0.9)}, ${ok('glow-2', 0.3)} 45%, transparent 70%)`,
        `radial-gradient(ellipse at 50% 20%, transparent 40%, ${ok('background', 0.85)} 100%), ${ok('primary')}`,
        `radial-gradient(circle at 30% 25%, ${ok('glow', 0.9)}, ${ok('primary', 0.55)})`,
        `radial-gradient(circle 80px at calc(100% - 20px) calc(100% + 10px), ${ok('glow-2', 0.7)}, transparent)`,
        `radial-gradient(circle closest-side at 30% 50%, ${ok('glow')}, transparent)`,
        `radial-gradient(ellipse 60px 30px at 50% 50%, ${ok('destructive')}, transparent)`,
        `linear-gradient(to right, ${ok('muted')} 30%, ${ok('primary')} 30% 70%, ${ok('muted')} 70%)`,
        `linear-gradient(135deg, ${ok('primary')}, ${ok('glow-2', 0.3)})`,
    ];
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            {backgrounds.map((background, i) => (
                <div key={i} style={{ ...cell(i), background }} />
            ))}
        </div>
    );
}

const SIZES = [12, 14, 16, 20, 24];
const WEIGHTS = [400, 500, 600, 700];

function Text() {
    return (
        <div
            style={{
                display: 'flex',
                flexDirection: 'column',
                gap: 6,
                color: ok('foreground'),
            }}
        >
            {SIZES.map((s) => (
                <div key={s} style={{ fontSize: s, lineHeight: 1.4 }}>
                    Glass tokens {s}
                </div>
            ))}
            {WEIGHTS.map((w) => (
                <div key={w} style={{ fontSize: 16, fontWeight: w, lineHeight: 1.4 }}>
                    Weight {w} Hamburgefonts
                </div>
            ))}
            <div
                style={{
                    fontSize: 32,
                    fontWeight: 600,
                    letterSpacing: '-0.025em',
                    lineHeight: 1.2,
                }}
            >
                Tight heading
            </div>
            <div style={{ fontSize: 14, color: ok('muted-foreground'), lineHeight: 1.4 }}>
                Muted text in the muted colour
            </div>
        </div>
    );
}

// Busy colour behind glass, so blur and saturation show.
function Behind() {
    const blob = (left: number, top: number, size: number, color: string): CSSProperties => ({
        position: 'absolute',
        left,
        top,
        width: size,
        height: size,
        borderRadius: 9999,
        background: color,
    });
    return (
        <>
            <div style={blob(20, 30, 120, ok('primary'))} />
            <div style={blob(170, 120, 90, ok('glow-2'))} />
            <div style={blob(300, 20, 110, ok('destructive'))} />
            <div
                style={{
                    position: 'absolute',
                    left: 40,
                    top: 190,
                    width: 400,
                    height: 24,
                    background: ok('foreground', 0.8),
                }}
            />
            <div
                style={{
                    position: 'absolute',
                    left: 60,
                    top: 250,
                    fontSize: 28,
                    fontWeight: 600,
                    color: ok('foreground'),
                }}
            >
                Behind the glass
            </div>
        </>
    );
}

function Glass() {
    const card = (left: number, blur: boolean): CSSProperties => ({
        position: 'absolute',
        left,
        top: 60,
        width: 200,
        height: 240,
        borderRadius: 'calc(var(--radius) + 2px)',
        background: `linear-gradient(180deg, ${ok('card', 0.82)}, ${ok('card', 0.7)})`,
        border: `1px solid ${ok('tint', 0.07)}`,
        boxShadow: 'inset 0 1px 0 hsl(0 0% 100% / 0.06), var(--glass-shadow)',
        ...(blur ? { backdropFilter: 'blur(18px) saturate(1.4)' } : {}),
    });
    return (
        <div style={{ position: 'absolute', inset: 0 }}>
            <Behind />
            <div style={card(16, false)} />
            <div style={card(248, true)} />
        </div>
    );
}

export const FIXTURES: Record<string, () => ReactNode> = {
    glass: Glass,
    radial: Radial,
    colors: Colors,
    borders: Borders,
    shadows: Shadows,
    gradients: Gradients,
    text: Text,
};
