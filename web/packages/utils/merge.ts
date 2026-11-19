/**
 * Resolves Tailwind class conflicts: when two classes set the same property
 * (under the same variants), the later one wins and the earlier one is
 * dropped, so `cx('w-full px-3', className)` with className "w-40 p-1" gives
 * "w-40 p-1". A class that covers several others (p over px, rounded over
 * rounded-t, border over border-t) removes them when it comes later.
 *
 * It knows the core utilities, not every one: classes it doesn't recognise
 * (your own, plugins, zen__ hooks) are always kept, in order.
 */
export function mergeClasses(classes: string): string {
    const cached = cache.get(classes);
    if (cached !== undefined) return cached;

    const tokens = classes.split(/\s+/).filter(Boolean);
    const taken = new Set<string>();
    const kept: string[] = [];
    // Walk from the end: the last class for a property wins.
    for (let i = tokens.length - 1; i >= 0; i--) {
        const token = tokens[i];
        const parsed = parse(token);
        if (!parsed) {
            kept.push(token);
            continue;
        }
        const scope = parsed.scope;
        if (taken.has(scope + parsed.group)) continue;
        taken.add(scope + parsed.group);
        for (const covered of COVERS[parsed.group] ?? []) taken.add(scope + covered);
        kept.push(token);
    }
    const out = kept.reverse().join(' ');

    if (cache.size >= 1000) cache.clear();
    cache.set(classes, out);
    return out;
}

const cache = new Map<string, string>();

/** A class's property group, and the variants and importance it applies under. */
function parse(token: string): { group: string; scope: string } | null {
    const parts = split(token, ':');
    let base = parts.pop()!;
    let important = false;
    if (base.startsWith('!')) [important, base] = [true, base.slice(1)];
    else if (base.endsWith('!')) [important, base] = [true, base.slice(0, -1)];
    if (base.startsWith('-')) base = base.slice(1);
    const group = groupOf(base);
    if (!group) return null;
    // Variant order doesn't change what a class applies to (hover:focus: = focus:hover:).
    return { group, scope: parts.sort().join(':') + (important ? '!' : '') + '|' };
}

/** Splits "md:hover:[mask:x]" at each `sep` outside brackets, parentheses and quotes. */
function split(value: string, sep: string): string[] {
    const parts: string[] = [];
    let depth = 0;
    let start = 0;
    for (let i = 0; i < value.length; i++) {
        const ch = value[i];
        if (ch === '\\') i++;
        else if (ch === '"' || ch === "'") {
            const end = value.indexOf(ch, i + 1);
            i = end < 0 ? value.length : end;
        } else if (ch === '[' || ch === '(' || ch === '{') depth++;
        else if (ch === ']' || ch === ')' || ch === '}') depth--;
        else if (ch === sep && depth === 0) {
            parts.push(value.slice(start, i));
            start = i + 1;
        }
    }
    parts.push(value.slice(start));
    return parts;
}

// ── Values ──

const NUMBER = /^\d+(\.\d+)?$/;

/** The value without its modifier: "tint/10" → "tint", "sm/6" → "sm", "[red]/[0.5]" → "[red]". */
const bare = (v: string) => split(v, '/')[0];
const hasModifier = (v: string) => split(v, '/').length > 1;

/** An arbitrary value as Tailwind reads it ("[length:2px]", "(--x)" is var(--x)); null for a named one. */
function arbitrary(v: string): { hint: string | null; value: string } | null {
    const b = bare(v);
    const open = b[0];
    if (!((open === '[' && b.endsWith(']')) || (open === '(' && b.endsWith(')')))) return null;
    let value = b.slice(1, -1);
    const hint = /^[a-z-]+:/.exec(value)?.[0].slice(0, -1) ?? null;
    if (hint) value = value.slice(hint.length + 1);
    value = value.replaceAll('_', ' ');
    return { hint, value: open === '(' ? `var(${value})` : value };
}

const NUM = String.raw`[+-]?\d*\.?\d+(?:[eE][+-]?\d+)?`;
const NUMBER_VALUE = new RegExp(`^${NUM}$`);
const PERCENTAGE = new RegExp(`^${NUM}%$`);
const LENGTH = new RegExp(
    `^${NUM}(cm|mm|Q|in|pc|pt|px|em|ex|ch|rem|lh|rlh|vw|vh|vmin|vmax|vb|vi|svw|svh|lvw|lvh|dvw|dvh|cqw|cqh|cqi|cqb|cqmin|cqmax)$`,
);
const MATH = 'calc min max clamp mod rem sin cos tan asin acos atan atan2 pow sqrt hypot log exp round'.split(' ');
const COLOR_FUNCTION = /^(rgba?|hsla?|hwb|color|(ok)?(lab|lch)|light-dark|color-mix|--alpha)\(/i;
const COLOR_NAMES = new Set(
    `black silver gray white maroon red purple fuchsia green lime olive yellow navy blue teal aqua aliceblue
    antiquewhite aquamarine azure beige bisque blanchedalmond blueviolet brown burlywood cadetblue chartreuse
    chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey
    darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue
    darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick
    floralwhite forestgreen gainsboro ghostwhite gold goldenrod greenyellow grey honeydew hotpink indianred indigo
    ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow
    lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray lightslategrey
    lightsteelblue lightyellow limegreen linen magenta mediumaquamarine mediumblue mediumorchid mediumpurple
    mediumseagreen mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose
    moccasin navajowhite oldlace olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred
    papayawhip peachpuff peru pink plum powderblue rebeccapurple rosybrown royalblue saddlebrown salmon sandybrown
    seagreen seashell sienna skyblue slateblue slategray slategrey snow springgreen steelblue tan thistle tomato
    turquoise violet wheat whitesmoke yellowgreen transparent currentcolor canvas canvastext linktext visitedtext
    activetext buttonface buttontext buttonborder field fieldtext highlight highlighttext selecteditem
    selecteditemtext mark marktext graytext accentcolor accentcolortext`.split(/\s+/),
);
const GENERIC_FONTS = new Set(
    'serif sans-serif monospace cursive fantasy system-ui ui-serif ui-sans-serif ui-monospace ui-rounded math emoji fangsong'.split(
        ' ',
    ),
);
const ABSOLUTE_SIZES = new Set('xx-small x-small small medium large x-large xx-large xxx-large'.split(' '));
const IMAGE = /^(url\(.*\)$|(repeating-)?(conic|linear|radial)-gradient\(|(element|image|cross-fade|image-set)\()/;

const notVar = (v: string) => !v.startsWith('var(');
const isMath = (v: string) => MATH.some((f) => v.includes(f + '('));
const isNumber = (v: string) => NUMBER_VALUE.test(v) || isMath(v);
const isPercentage = (v: string) => PERCENTAGE.test(v) || isMath(v);
const isLength = (v: string) => LENGTH.test(v) || /^--spacing\(/i.test(v) || isMath(v);

/** Tailwind's data types, told apart in an arbitrary value as Tailwind tells them apart. */
const TYPES = {
    color: (v: string) => v[0] === '#' || COLOR_FUNCTION.test(v) || COLOR_NAMES.has(v.toLowerCase()),
    length: isLength,
    percentage: isPercentage,
    number: isNumber,
    url: (v: string) => /^url\(.*\)$/.test(v),
    image: (v: string) => {
        const layers = split(v, ',').filter(notVar);
        return layers.length > 0 && layers.every((l) => IMAGE.test(l));
    },
    position: (v: string) => {
        const parts = split(v, ' ').filter(notVar);
        return (
            parts.length > 0 &&
            parts.every((p) => /^(center|top|right|bottom|left)$/.test(p) || isLength(p) || isPercentage(p))
        );
    },
    'bg-size': (v: string) => {
        let sizes = 0;
        for (const layer of split(v, ',')) {
            if (layer === 'cover' || layer === 'contain') {
                sizes++;
                continue;
            }
            const parts = split(layer, ' ');
            if (parts.length > 2) return false;
            if (parts.every((p) => p === 'auto' || isLength(p) || isPercentage(p))) sizes++;
        }
        return sizes > 0;
    },
    'line-width': (v: string) =>
        split(v, ' ').every((p) => isLength(p) || isNumber(p) || /^(thin|medium|thick)$/.test(p)),
    'family-name': (v: string) => {
        const names = split(v, ',');
        return !names.some((n) => /^\d/.test(n)) && names.some(notVar);
    },
    'generic-name': (v: string) => GENERIC_FONTS.has(v),
    'absolute-size': (v: string) => ABSOLUTE_SIZES.has(v),
    'relative-size': (v: string) => v === 'larger' || v === 'smaller',
};
type DataType = keyof typeof TYPES;

/**
 * An arbitrary value's data type, which decides the property Tailwind sets: its
 * type hint, else the first of the utility's `types` it parses as (null for none,
 * and for a var()). Undefined for a named value.
 */
function typeOf(v: string, types: DataType[]): string | null | undefined {
    const a = arbitrary(v);
    if (!a) return undefined;
    if (a.hint) return a.hint;
    if (!notVar(a.value)) return null;
    return types.find((t) => TYPES[t](a.value)) ?? null;
}

// ── Groups ──

const SIDES = ['x', 'y', 't', 'r', 'b', 'l', 's', 'e', 'bs', 'be'];
const CORNERS = ['t', 'r', 'b', 'l', 's', 'e', 'tl', 'tr', 'br', 'bl', 'ss', 'se', 'es', 'ee'];

/** Classes that are the whole utility, no value. */
const EXACT: Record<string, string> = {};
const exact = (group: string, names: string) => names.split(' ').forEach((n) => (EXACT[n] = group));
exact(
    'display',
    'block inline-block inline flex inline-flex grid inline-grid contents hidden flow-root list-item table inline-table table-row table-cell table-caption table-column table-row-group table-header-group table-footer-group',
);
exact('position', 'static fixed absolute relative sticky');
exact('visibility', 'visible invisible collapse');
exact('isolation', 'isolate isolation-auto');
exact('truncate', 'truncate');
exact('text-overflow', 'text-ellipsis text-clip');
exact('text-transform', 'uppercase lowercase capitalize normal-case');
exact('font-style', 'italic not-italic');
exact('text-decoration-line', 'underline overline line-through no-underline');
exact('font-smoothing', 'antialiased subpixel-antialiased');
exact('sr-only', 'sr-only');
exact('not-sr-only', 'not-sr-only');
exact('word-break', 'break-all break-keep');
exact('overflow-wrap', 'break-words');
exact('break-normal', 'break-normal');
exact('flex-direction', 'flex-row flex-row-reverse flex-col flex-col-reverse');
exact('flex-wrap', 'flex-wrap flex-wrap-reverse flex-nowrap');
exact('border-style', 'border-solid border-dashed border-dotted border-double border-hidden border-none');
exact('border-collapse', 'border-collapse border-separate');
exact('table-layout', 'table-auto table-fixed');
exact('box-sizing', 'box-border box-content');
exact('grow', 'grow flex-grow');
exact('shrink', 'shrink flex-shrink');
exact('transition', 'transition');
exact('transition-property', 'transition-none');
exact('transition-behavior', 'transition-discrete transition-normal');
exact('translate-property', 'translate-none translate-3d');
exact('scale-property', 'scale-none scale-3d');
exact('bg-gradient', 'bg-radial bg-conic');
exact('shadow', 'shadow');
exact('ring-w', 'ring');
exact('inset-ring-w', 'inset-ring');
exact('ring-inset', 'ring-inset');
exact('outline-w', 'outline');
exact('outline-hidden', 'outline-hidden');
exact('border-w', 'border');
exact('rounded', 'rounded');
for (const s of SIDES) exact(`border-w-${s}`, `border-${s}`);
for (const c of CORNERS) exact(`rounded-${c}`, `rounded-${c}`);

type Resolve = string | ((value: string) => string | null);

/** A width, or a colour: Tailwind reads an arbitrary value as a width when it parses as one of `widths`. */
const widthOrColor =
    (width: string, color: string, types: DataType[], widths: string[]) =>
    (v: string): string => {
        const type = typeOf(v, types);
        if (type === undefined) return NUMBER.test(v) ? width : color;
        return type !== null && widths.includes(type) ? width : color;
    };

/** A shadow, or its colour. An opacity modifier sets the shadow's alpha too. */
const shadowOrColor =
    (group: string, sizes: RegExp) =>
    (v: string): string => {
        const type = typeOf(v, ['color']);
        const isShadow = type === undefined ? sizes.test(bare(v)) : type !== 'color';
        if (!isShadow) return group + '-color';
        return hasModifier(v) ? group + '-alpha' : group;
    };

/** "prefix-value" utilities, by prefix; a function picks the group from the value. */
const PREFIXES: Record<string, Resolve> = {
    inset: 'inset',
    'inset-x': 'inset-x',
    'inset-y': 'inset-y',
    'inset-s': 'start',
    'inset-e': 'end',
    'inset-bs': 'inset-bs',
    'inset-be': 'inset-be',
    top: 'top',
    right: 'right',
    bottom: 'bottom',
    left: 'left',
    start: 'start',
    end: 'end',
    z: 'z',
    order: 'order',
    basis: 'basis',
    grow: 'grow',
    shrink: 'shrink',
    'flex-grow': 'grow',
    'flex-shrink': 'shrink',
    flex: 'flex',
    'grid-cols': 'grid-cols',
    'grid-rows': 'grid-rows',
    'grid-flow': 'grid-flow',
    'auto-cols': 'auto-cols',
    'auto-rows': 'auto-rows',
    col: 'col',
    'col-span': 'col-span',
    'col-start': 'col-start',
    'col-end': 'col-end',
    row: 'row',
    'row-span': 'row-span',
    'row-start': 'row-start',
    'row-end': 'row-end',
    gap: 'gap',
    'gap-x': 'gap-x',
    'gap-y': 'gap-y',
    'space-x': (v) => (v === 'reverse' ? 'space-x-reverse' : 'space-x'),
    'space-y': (v) => (v === 'reverse' ? 'space-y-reverse' : 'space-y'),
    w: 'w',
    'min-w': 'min-w',
    'max-w': 'max-w',
    h: 'h',
    'min-h': 'min-h',
    'max-h': 'max-h',
    size: 'size',
    justify: 'justify-content',
    'justify-items': 'justify-items',
    'justify-self': 'justify-self',
    items: 'align-items',
    self: 'align-self',
    content: (v) => (v === 'none' || v.startsWith('[') || v.startsWith('(') ? 'content' : 'align-content'),
    'place-content': 'place-content',
    'place-items': 'place-items',
    'place-self': 'place-self',
    overflow: 'overflow',
    'overflow-x': 'overflow-x',
    'overflow-y': 'overflow-y',
    'border-spacing': 'border-spacing',
    'border-spacing-x': 'border-spacing-x',
    'border-spacing-y': 'border-spacing-y',
    bg: (v) => {
        const type = typeOf(v, ['image', 'color', 'percentage', 'position', 'bg-size', 'length', 'url']);
        if (type === 'percentage' || type === 'position') return 'bg-position';
        if (type === 'bg-size' || type === 'length' || type === 'size') return 'bg-size';
        if (type === 'image' || type === 'url') return 'bg-image';
        if (type !== undefined) return 'bg-color';
        const b = bare(v);
        if (['fixed', 'local', 'scroll'].includes(b)) return 'bg-attachment';
        if (/^(clip|origin)-/.test(b)) return 'bg-' + b.split('-')[0];
        if (/^(repeat|no-repeat)/.test(b)) return 'bg-repeat';
        if (['auto', 'cover', 'contain'].includes(b)) return 'bg-size';
        if (/^(top|bottom|left|right|center)/.test(b)) return 'bg-position';
        if (b === 'none') return 'bg-image';
        if (/^(linear|radial|conic|gradient)-/.test(b)) return 'bg-gradient';
        return 'bg-color';
    },
    'bg-blend': 'bg-blend',
    'bg-size': 'bg-size',
    'bg-position': 'bg-position',
    text: (v) => {
        const type = typeOf(v, ['color', 'length', 'percentage', 'absolute-size', 'relative-size']);
        // A size sets the line-height too when it has one: a /modifier, or a theme size's own.
        const size = (lineHeight: boolean) => (lineHeight || hasModifier(v) ? 'font-size' : 'font-size-only');
        if (type !== undefined)
            return type !== null && /^(size|length|percentage|absolute-size|relative-size)$/.test(type)
                ? size(false)
                : 'text-color';
        const b = bare(v);
        if (['left', 'center', 'right', 'justify', 'start', 'end'].includes(b)) return 'text-align';
        if (['wrap', 'nowrap', 'balance', 'pretty'].includes(b)) return 'text-wrap';
        if (/^(xs|sm|base|lg|\d?xl)$/.test(b)) return size(true);
        // Zen's theme adds 2xs, with no line-height.
        if (b === '2xs') return size(false);
        return 'text-color';
    },
    'text-shadow': shadowOrColor('text-shadow', /^(2xs|xs|sm|md|lg|none)$/),
    font: (v) => {
        const type = typeOf(v, ['number', 'generic-name', 'family-name']);
        if (type !== undefined)
            return type === 'generic-name' || type === 'family-name' ? 'font-family' : 'font-weight';
        return /^(thin|extralight|light|normal|medium|semibold|bold|extrabold|black)$/.test(v)
            ? 'font-weight'
            : 'font-family';
    },
    'font-stretch': 'font-stretch',
    'font-features': 'font-features',
    leading: 'leading',
    tracking: 'tracking',
    whitespace: 'whitespace',
    'line-clamp': 'line-clamp',
    align: 'vertical-align',
    opacity: 'opacity',
    // glow-focus is Zen's own.
    shadow: shadowOrColor('shadow', /^(2xs|xs|sm|md|lg|xl|2xl|inner|none|glow-focus)$/),
    'inset-shadow': shadowOrColor('inset-shadow', /^(2xs|xs|sm|none)$/),
    ring: widthOrColor('ring-w', 'ring-color', ['color', 'length'], ['length']),
    'inset-ring': widthOrColor('inset-ring-w', 'inset-ring-color', ['color', 'length'], ['length']),
    'ring-offset': widthOrColor('ring-offset-w', 'ring-offset-color', ['color', 'length'], ['length']),
    outline: (v) =>
        v === 'hidden'
            ? 'outline-hidden'
            : ['none', 'solid', 'dashed', 'dotted', 'double'].includes(v)
              ? 'outline-style'
              : outlineWidthOrColor(v),
    'outline-offset': 'outline-offset',
    cursor: 'cursor',
    'pointer-events': 'pointer-events',
    select: 'user-select',
    resize: 'resize',
    transition: 'transition',
    duration: (v) => (v === 'initial' ? 'duration-var' : 'duration'),
    ease: (v) => (v === 'initial' ? 'ease-var' : 'ease'),
    delay: 'delay',
    animate: 'animate',
    // An arbitrary scale sets the scale property alone, not its axes.
    scale: (v) => (arbitrary(v) ? 'scale-property' : 'scale'),
    'scale-x': 'scale-x',
    'scale-y': 'scale-y',
    'scale-z': 'scale-z',
    rotate: 'rotate',
    'rotate-x': 'rotate-x',
    'rotate-y': 'rotate-y',
    'rotate-z': 'rotate-z',
    translate: 'translate',
    'translate-x': 'translate-x',
    'translate-y': 'translate-y',
    'translate-z': 'translate-z',
    origin: 'transform-origin',
    fill: 'fill',
    stroke: widthOrColor(
        'stroke-w',
        'stroke-color',
        ['color', 'number', 'length', 'percentage'],
        ['number', 'length', 'percentage'],
    ),
    aspect: 'aspect',
    object: (v) => (['contain', 'cover', 'fill', 'none', 'scale-down'].includes(v) ? 'object-fit' : 'object-position'),
    blur: 'blur',
    'backdrop-blur': 'backdrop-blur',
    'mix-blend': 'mix-blend',
    appearance: 'appearance',
    'will-change': 'will-change',
    'underline-offset': 'underline-offset',
    accent: 'accent-color',
    caret: 'caret-color',
    float: 'float',
    clear: 'clear',
    columns: 'columns',
    rounded: 'rounded',
    border: widthOrColor('border-w', 'border-color', ['color', 'line-width', 'length'], ['line-width', 'length']),
};
const outlineWidthOrColor = widthOrColor(
    'outline-w',
    'outline-color',
    ['color', 'length', 'number', 'percentage'],
    ['length', 'number', 'percentage'],
);
for (const p of ['p', 'm']) {
    PREFIXES[p] = p;
    for (const s of SIDES) PREFIXES[p + s] = p + s;
}
for (const s of SIDES)
    PREFIXES[`border-${s}`] = widthOrColor(
        `border-w-${s}`,
        `border-color-${s}`,
        ['color', 'line-width', 'length'],
        ['line-width', 'length'],
    );
for (const c of CORNERS) PREFIXES[`rounded-${c}`] = `rounded-${c}`;

/** Zen's own utilities that share a core prefix but set something else (text-glow is a text shadow). */
const OWN = new Set(['text-glow', 'text-aurora']);

/** Longest prefix first, so "min-w-0" is min-w rather than something shorter. */
const PREFIX_LIST = Object.keys(PREFIXES).sort((a, b) => b.length - a.length);

function groupOf(base: string): string | null {
    if (OWN.has(base)) return null;
    if (EXACT[base]) return EXACT[base];
    // Arbitrary property: [mask-image:…] is its own group, per property.
    if (base.startsWith('[')) {
        const colon = base.indexOf(':');
        return colon > 1 ? 'prop:' + base.slice(1, colon) : null;
    }
    for (const prefix of PREFIX_LIST) {
        if (!base.startsWith(prefix + '-')) continue;
        const resolve = PREFIXES[prefix];
        return typeof resolve === 'string' ? resolve : resolve(base.slice(prefix.length + 1));
    }
    return null;
}

/** Groups that a later class of this group overrides as well: it sets every property they set. */
const COVERS: Record<string, string[]> = {
    p: SIDES.map((s) => 'p' + s),
    m: SIDES.map((s) => 'm' + s),
    px: ['pl', 'pr', 'ps', 'pe'],
    py: ['pt', 'pb', 'pbs', 'pbe'],
    mx: ['ml', 'mr', 'ms', 'me'],
    my: ['mt', 'mb', 'mbs', 'mbe'],
    inset: ['inset-x', 'inset-y', 'top', 'right', 'bottom', 'left', 'start', 'end', 'inset-bs', 'inset-be'],
    'inset-x': ['left', 'right', 'start', 'end'],
    'inset-y': ['top', 'bottom', 'inset-bs', 'inset-be'],
    size: ['w', 'h'],
    gap: ['gap-x', 'gap-y'],
    overflow: ['overflow-x', 'overflow-y'],
    truncate: ['overflow', 'overflow-x', 'overflow-y', 'text-overflow', 'whitespace'],
    'sr-only': ['not-sr-only'],
    'space-x': ['space-x-reverse'],
    'space-y': ['space-y-reverse'],
    'break-normal': ['word-break', 'overflow-wrap'],
    'border-spacing': ['border-spacing-x', 'border-spacing-y'],
    'border-w': SIDES.map((s) => 'border-w-' + s),
    'border-w-x': ['border-w-l', 'border-w-r', 'border-w-s', 'border-w-e'],
    'border-w-y': ['border-w-t', 'border-w-b', 'border-w-bs', 'border-w-be'],
    'border-color': SIDES.map((s) => 'border-color-' + s),
    'border-color-x': ['border-color-l', 'border-color-r', 'border-color-s', 'border-color-e'],
    'border-color-y': ['border-color-t', 'border-color-b', 'border-color-bs', 'border-color-be'],
    rounded: CORNERS.map((c) => 'rounded-' + c),
    'rounded-t': ['rounded-tl', 'rounded-tr'],
    'rounded-r': ['rounded-tr', 'rounded-br'],
    'rounded-b': ['rounded-br', 'rounded-bl'],
    'rounded-l': ['rounded-tl', 'rounded-bl'],
    'rounded-s': ['rounded-ss', 'rounded-es'],
    'rounded-e': ['rounded-se', 'rounded-ee'],
    'bg-gradient': ['bg-image'],
    'font-size': ['font-size-only'],
    'shadow-alpha': ['shadow'],
    'inset-shadow-alpha': ['inset-shadow'],
    'text-shadow-alpha': ['text-shadow'],
    'outline-hidden': ['outline-style'],
    transition: ['transition-property'],
    duration: ['duration-var'],
    ease: ['ease-var'],
    translate: ['translate-x', 'translate-y', 'translate-property'],
    'translate-x': ['translate-property'],
    'translate-y': ['translate-property'],
    'translate-z': ['translate-property'],
    scale: ['scale-x', 'scale-y', 'scale-z', 'scale-property'],
    'scale-x': ['scale-property'],
    'scale-y': ['scale-property'],
    'scale-z': ['scale-property'],
    flex: ['grow', 'shrink', 'basis'],
};
