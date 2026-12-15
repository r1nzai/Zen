import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vite-plus/test';

function sources(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
        const path = join(dir, entry.name);
        // Examples and the showcase are app code, not shipped in dist.
        if (entry.isDirectory()) return entry.name === 'examples' || entry.name === 'showcase' ? [] : sources(path);
        return /\.tsx?$/.test(entry.name) && !/\.(test|stories)\.tsx?$/.test(entry.name) ? [path] : [];
    });
}

describe('group variants', () => {
    // A bare group-* variant reads any .group above it, the app's too: a Table in an app's
    // hovered group card lit every row. And an app's Tailwind builds every class in Zen's
    // dist, so a bare group-has-* becomes `.group:has(…) *`, re-checked on every .group in
    // the app (a tree's rows) on each DOM change, whether or not the component is used.
    it('name the group they read', () => {
        const bare = sources('packages').flatMap((file) =>
            [...readFileSync(file, 'utf8').matchAll(/\b(?:group-[a-z-]+(?:\[[^\]]*\])?|peer-has-\[[^\]]*\]):/g)].map(
                ([match]) => `${file}: ${match}`,
            ),
        );
        expect(bare).toEqual([]);
    });
});

describe("theme.css's :has rules", () => {
    // `:has(…) x` with nothing before :has puts every element's ancestors through it: a list
    // with selected rows (a tree) re-checked them all as rows came and went.
    it('start from a class or element of their own', () => {
        const css = readFileSync('packages/theme.css', 'utf8');
        expect(css.match(/(?:^|[\s,>+~(])(?<!\w):has\(/gm) ?? []).toEqual([]);
    });
});
