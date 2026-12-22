import cargo from '../../rust/Cargo.toml?raw';
import crate from '../../rust/zen/Cargo.toml?raw';
import { COMPONENTS } from './pages';

/** The GPUI library's side of the docs, read from rust/ so neither can go stale. */

/** Its components: every web one. What these two pages cover is done with functions there. */
export const GPUI_COMPONENTS = COMPONENTS.filter((c) => c.slug !== 'locale-provider' && c.slug !== 'theming');

/** Its releases are its own: a tag needn't be on npm too. */
const version = /^version = "(.+)"$/m.exec(crate)![1];

export const ENGINE = 'https://github.com/r1nzai/gpui';

/** An app's dependencies: the engine's lines are Zen's own, so Cargo sees one GPUI. */
export const GPUI_DEPENDENCIES = [
    '[dependencies]',
    `zen = { package = "rinzai-zen", git = "https://github.com/r1nzai/Zen", tag = "v${version}" }`,
    ...cargo.split('\n').filter((line) => /^gpui(_platform)? = /.test(line)),
].join('\n');
