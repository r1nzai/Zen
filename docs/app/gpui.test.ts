import { spawnSync } from 'node:child_process';

import { describe, expect, it } from 'vite-plus/test';

import crate from '../../rust/zen/Cargo.toml?raw';
import lib from '../../rust/zen/src/lib.rs?raw';
import { GPUI_COMPONENTS, GPUI_DEPENDENCIES } from './gpui';

describe('Zen for GPUI', () => {
    it('has every component its page lists', () => {
        const names = new Set(lib.match(/\w+/g));
        const missing = GPUI_COMPONENTS.filter(
            (c) => !names.has(c.slug.replaceAll('-', '_')) && !c.parts.some((part) => names.has(part)),
        );
        expect(missing.map((c) => c.slug)).toEqual([]);
    });

    it('names the crate’s release, with the engine Zen is built on', () => {
        const tag = GPUI_DEPENDENCIES.match(/tag = "v([\d.]+)"/)?.[1];
        expect(crate).toContain(`version = "${tag}"`);
        expect(GPUI_DEPENDENCIES.match(/^gpui(_platform)? = .*rev = "[0-9a-f]{40}"/gm)).toHaveLength(2);
    });

    // Moving the engine without a release would give apps two GPUIs that don't fit together.
    it('names the engine that release was built on', ({ skip }) => {
        const tag = GPUI_DEPENDENCIES.match(/tag = "(v[\d.]+)"/)![1];
        const { status, stdout } = spawnSync('git', ['show', `${tag}:rust/Cargo.toml`], { encoding: 'utf8' });
        if (status !== 0) skip('the release isn’t tagged here yet');
        for (const line of GPUI_DEPENDENCIES.match(/^gpui.*$/gm)!) expect(stdout).toContain(line);
    });
});
