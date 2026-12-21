// Scenes drawn identically by the web and by rust/parity, to measure Zen for GPUI against the web.
import type { CSSProperties, ReactNode } from "react";

export const SIZE = { width: 480, height: 360 };

const ok = (token: string, alpha = 1) => `oklch(var(--${token}) / ${alpha})`;

export const COLOR_TOKENS = [
  "background",
  "foreground",
  "card",
  "popover",
  "primary",
  "primary-foreground",
  "secondary",
  "muted",
  "muted-foreground",
  "accent",
  "destructive",
  "destructive-foreground",
  "border",
  "input",
  "ring",
  "glow",
  "glow-2",
  "tint",
];

const row: CSSProperties = {
  display: "flex",
  gap: 16,
  alignItems: "flex-start",
};

function Colors() {
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(6, 48px)",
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
  "calc(var(--radius) - 4px)",
  "calc(var(--radius) - 2px)",
  "var(--radius)",
  "calc(var(--radius) + 2px)",
  "9999px",
];

function Borders() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
      <div style={row}>
        {RADII.map((r) => (
          <div
            key={r}
            style={{
              width: 72,
              height: 56,
              borderRadius: r,
              border: `1px solid ${ok("tint", 0.1)}`,
              background: ok("tint", 0.03),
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
              border: `2px solid ${ok("ring", 0.5)}`,
              background: ok("primary", 0.15),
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
    borderRadius: "var(--radius)",
    background: ok("card"),
  };
  return (
    <div style={{ ...row, gap: 32, paddingTop: 24 }}>
      <div style={{ ...box, boxShadow: "var(--glass-shadow)" }} />
      <div style={{ ...box, boxShadow: "var(--popup-shadow)" }} />
      <div
        style={{
          ...box,
          boxShadow:
            "inset 0 1px 0 hsl(0 0% 100% / 0.06), 0 0 0 1px oklch(var(--glow) / 0.55), 0 0 22px -6px oklch(var(--glow) / 0.7)",
        }}
      />
    </div>
  );
}

function Gradients() {
  const box: CSSProperties = {
    width: 200,
    height: 120,
    borderRadius: "var(--radius)",
  };
  return (
    <div style={row}>
      <div
        style={{
          ...box,
          background: `linear-gradient(180deg, ${ok("card", 0.82)}, ${ok("card", 0.7)})`,
        }}
      />
      <div
        style={{
          ...box,
          background: `linear-gradient(to bottom, oklch(1 0 0 / 0.16), transparent), ${ok("primary")}`,
        }}
      />
    </div>
  );
}

const SIZES = [12, 14, 16, 20, 24];
const WEIGHTS = [400, 500, 600, 700];

function Text() {
  return (
    <div
      style={{
        display: "flex",
        flexDirection: "column",
        gap: 6,
        color: ok("foreground"),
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
          letterSpacing: "-0.025em",
          lineHeight: 1.2,
        }}
      >
        Tight heading
      </div>
      <div
        style={{ fontSize: 14, color: ok("muted-foreground"), lineHeight: 1.4 }}
      >
        Muted text in the muted colour
      </div>
    </div>
  );
}

export const FIXTURES: Record<string, () => ReactNode> = {
  colors: Colors,
  borders: Borders,
  shadows: Shadows,
  gradients: Gradients,
  text: Text,
};
