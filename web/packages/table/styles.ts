/**
 * A row's hover and selected tint, on each of its cells: layered over the cell's own
 * background, so sticky cells stay opaque (a translucent colour would show the scrolled
 * content through them).
 */
export const ROW_TINT =
    'group-hover/row:[background-image:linear-gradient(oklch(var(--tint)/0.035),oklch(var(--tint)/0.035))] group-data-selected/row:[background-image:linear-gradient(oklch(var(--primary)/0.09),oklch(var(--primary)/0.09))]';
