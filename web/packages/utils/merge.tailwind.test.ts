// @vitest-environment node
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

import { __unstable__loadDesignSystem } from 'tailwindcss';

import { mergeClasses } from './merge';

/**
 * mergeClasses against the CSS Tailwind itself compiles, with Zen's theme: of two
 * classes, the first may be dropped only when the second sets every property the
 * first sets. Every class Tailwind lists is checked, plus each functional utility
 * with arbitrary values of every kind, against each class of its family and each
 * class that sets any of the same properties.
 */

type Node = { kind: string; selector?: string; name?: string; params?: string; property?: string; nodes?: Node[] };

const SAMPLES = [
    '[1.5]',
    '[3]',
    '[550]',
    '[2px]',
    '[1.5rem]',
    '[50%]',
    '[200%_100%]',
    '[center_top]',
    '[thin]',
    '[45deg]',
    '[calc(1px+2px)]',
    '[red]',
    '[#fff]',
    '[url(x)]',
    '[linear-gradient(red,blue)]',
    '[ui-serif]',
    '[condensed]',
    '[multiply]',
    '[none]',
    '[var(--x)]',
    '[red]/50',
    '[length:2px]',
    '[size:2px]',
    '[percentage:50%]',
    '[number:2]',
    '[position:center]',
    '[color:red]',
    '[image:url(x)]',
    '[family-name:x]',
    '(--x)',
    '(--x)/50',
    '(length:--x)',
    '(color:--x)',
    '(image:--x)',
    '(number:--x)',
    '(position:--x)',
    '(size:--x)',
    '(family-name:--x)',
];

const SIDES = ['top', 'right', 'bottom', 'left'];
const LOGICAL = ['inline', 'block', 'inline-start', 'inline-end', 'block-start', 'block-end'];
const box = (p: string, s = '') => [...SIDES, ...LOGICAL].map((d) => `${p}-${d}${s}`);
const axis = (p: string, s = '', inline = true) =>
    (inline ? ['left', 'right', 'inline-start', 'inline-end'] : ['top', 'bottom', 'block-start', 'block-end']).map(
        (d) => `${p}-${d}${s}`,
    );
/** CSS shorthands and the longhands a later one overrides. */
const SHORTHANDS: Record<string, string[]> = {
    padding: box('padding'),
    'padding-inline': axis('padding'),
    'padding-block': axis('padding', '', false),
    margin: box('margin'),
    'margin-inline': axis('margin'),
    'margin-block': axis('margin', '', false),
    inset: [...SIDES, ...LOGICAL.map((d) => `inset-${d}`)],
    'inset-inline': ['left', 'right', 'inset-inline-start', 'inset-inline-end'],
    'inset-block': ['top', 'bottom', 'inset-block-start', 'inset-block-end'],
    ...Object.fromEntries(
        ['width', 'color', 'style'].flatMap((k) => [
            [`border-${k}`, box('border', `-${k}`)],
            [`border-inline-${k}`, axis('border', `-${k}`)],
            [`border-block-${k}`, axis('border', `-${k}`, false)],
        ]),
    ),
    'border-radius': [
        ...['top-left', 'top-right', 'bottom-right', 'bottom-left'].map((c) => `border-${c}-radius`),
        ...['start-start', 'start-end', 'end-start', 'end-end'].map((c) => `border-${c}-radius`),
    ],
    outline: ['outline-width', 'outline-style', 'outline-color'],
    gap: ['column-gap', 'row-gap'],
    overflow: ['overflow-x', 'overflow-y'],
    flex: ['flex-grow', 'flex-shrink', 'flex-basis'],
    'grid-column': ['grid-column-start', 'grid-column-end'],
    'grid-row': ['grid-row-start', 'grid-row-end'],
};

/** "path|property" for each declaration; nested selectors and media queries are part of the path. */
function properties(nodes: Node[], path = '', out = new Set<string>()): Set<string> {
    for (const n of nodes) {
        if (n.kind === 'declaration') {
            if (n.property !== '--tw-sort') out.add(path + '|' + n.property);
        } else if (n.kind === 'rule') properties(n.nodes!, path + n.selector + ' ', out);
        else if (n.kind === 'at-rule' && n.name === '@media')
            properties(n.nodes!, path + '@media ' + n.params + ' ', out);
        else if (n.nodes) properties(n.nodes, path, out);
    }
    return out;
}

function withLonghands(props: Set<string>): Set<string> {
    const out = new Set(props);
    const add = (path: string, p: string) => {
        out.add(path + '|' + p);
        for (const longhand of SHORTHANDS[p] ?? []) add(path, longhand);
    };
    for (const key of props) {
        const bar = key.lastIndexOf('|');
        add(key.slice(0, bar), key.slice(bar + 1));
    }
    return out;
}

async function compileAll() {
    const require = createRequire(import.meta.url);
    const theme = (path: string) => readFileSync(path, 'utf8').replace(/@import[^;]*;/g, '');
    const ds = await __unstable__loadDesignSystem(
        theme(require.resolve('tailwindcss/theme.css')) + theme(new URL('../theme.css', import.meta.url).pathname),
        { base: new URL('..', import.meta.url).pathname },
    );
    const names = new Set(ds.getClassList().map(([name]) => name));
    for (const root of ds.utilities.keys('functional')) for (const v of SAMPLES) names.add(`${root}-${v}`);
    const all = [...names];
    const asts = ds.candidatesToAst(all) as Node[][];

    // One class per (properties, value shape): bg-red-500 stands for every palette colour.
    const shape = (name: string) => {
        const c = ds.parseCandidate(name)[0];
        if (c.kind === 'arbitrary') return c.property;
        if (c.kind !== 'functional' || !c.value) return c.root;
        const mod = c.modifier ? '/' : '';
        if (c.value.kind === 'arbitrary')
            return `${c.root}:[${c.value.dataType}:${c.value.value.replace(/\d/g, '0')}]${mod}`;
        if (ds.resolveThemeValue('--color-' + c.value.value) !== undefined) return `${c.root}:color${mod}`;
        return `${c.root}:${c.value.value.replace(/^\d+(\.\d+)?$/, '0')}${mod}`;
    };
    const classes = new Map<string, Set<string>>();
    const seen = new Set<string>();
    all.forEach((name, i) => {
        const top = asts[i].filter((n) => n.kind === 'rule');
        if (!top.length) return;
        const props = properties(top.flatMap((n) => n.nodes!));
        const key = [...props].sort().join(' ') + '#' + shape(name);
        if (seen.has(key)) return;
        seen.add(key);
        classes.set(name, props);
    });
    return classes;
}

describe('mergeClasses against compiled Tailwind', () => {
    it('drops a class only when the class after it sets every property it sets', async () => {
        const classes = await compileAll();
        const covers = new Map([...classes].map(([name, props]) => [name, withLonghands(props)]));

        // Pairs from one family ("inset-0" and "inset-shadow-sm"), and pairs that share a property.
        const buckets = new Map<string, string[]>();
        const bucket = (key: string, name: string) => buckets.set(key, [...(buckets.get(key) ?? []), name]);
        for (const [name, props] of covers) {
            bucket('family:' + name.replace(/^-/, '').split('-')[0], name);
            for (const p of new Set([...props].map((k) => k.slice(k.lastIndexOf('|') + 1)))) bucket(p, name);
        }

        const checked = new Set<string>();
        const wrong = new Map<string, string>();
        for (const members of buckets.values()) {
            for (const a of members)
                for (const b of members) {
                    if (a === b || checked.has(a + ' ' + b)) continue;
                    checked.add(a + ' ' + b);
                    if (mergeClasses(`${a} ${b}`) !== b) continue;
                    const lost = [...classes.get(a)!].filter((p) => !covers.get(b)!.has(p));
                    if (!lost.length) continue;
                    // One example per kind of mistake.
                    const kind = `${[...classes.get(a)!].sort().join()} -> ${[...classes.get(b)!].sort().join()}`;
                    if (!wrong.has(kind)) wrong.set(kind, `"${a} ${b}" drops ${a}, losing ${lost.join(', ')}`);
                }
        }
        expect(checked.size).toBeGreaterThan(1_000_000);
        expect([...wrong.values()]).toEqual([]);
    }, 120_000);
});
