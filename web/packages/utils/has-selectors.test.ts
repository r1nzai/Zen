import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vite-plus/test';

function sources(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
        const path = join(dir, entry.name);
        if (entry.isDirectory()) return sources(path);
        return /\.tsx?$/.test(entry.name) && !/\.(test|stories)\.tsx?$/.test(entry.name) ? [path] : [];
    });
}

describe(':has through a group', () => {
    // An app's Tailwind builds every class in Zen's dist. A bare group-has-* becomes
    // `.group:has(…) *`, so Chrome re-checks every .group in the app (a tree's rows)
    // on each DOM change, whether or not the component is used.
    it('names the group or peer it reads', () => {
        const bare = sources('packages').filter((file) =>
            /\b(group|peer)-has-\[[^\]]*\](?!\/)/.test(readFileSync(file, 'utf8')),
        );
        expect(bare).toEqual([]);
    });
});
