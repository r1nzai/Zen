import cargo from '../../rust/Cargo.toml?raw';
import { version } from '../../web/package.json';
import { COMPONENTS } from './pages';

/** The GPUI library's side of the docs, read from rust/ so neither can go stale. */

/** Its components: every web one. What these two pages cover is done with functions there. */
export const GPUI_COMPONENTS = COMPONENTS.filter((c) => c.slug !== 'locale-provider' && c.slug !== 'theming');

export const ENGINE = 'https://github.com/r1nzai/gpui';

/** An app's dependencies: the engine's lines are Zen's own, so Cargo sees one GPUI. */
export const GPUI_DEPENDENCIES = [
    '[dependencies]',
    `zen = { package = "rinzai-zen", git = "https://github.com/r1nzai/Zen", tag = "v${version}" }`,
    ...cargo.split('\n').filter((line) => /^gpui(_platform)? = /.test(line)),
].join('\n');
