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
});
