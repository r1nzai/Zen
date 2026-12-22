# Zen

Dark glass for every platform: translucent surfaces, hairline borders that catch a pointer light, and one accent colour carrying the UI. One design, built natively for each platform, looking and working the same on all of them.

**[Documentation](https://zen.rinzai.dev)** · **[Showcase app](https://zen.rinzai.dev/showcase/)** · **[Storybook](https://zen.rinzai.dev/storybook/)**

| | Library | Platforms |
| --- | --- | --- |
| [`web/`](web) | [`@rinzai/zen`](https://www.npmjs.com/package/@rinzai/zen), React 19 and Tailwind v4 | Browsers |
| [`kotlin/`](kotlin) | [`dev.rinzai:zen`](https://central.sonatype.com/artifact/dev.rinzai/zen), Compose Multiplatform | Android, iOS, Windows, macOS, Linux |
| [`rust/`](rust) | [`rinzai-zen`](https://zen.rinzai.dev/gpui/), for [GPUI](https://github.com/r1nzai/gpui) | Windows, Linux |

## Layout

```
tokens/    the design: colours, glow, radii, motion (DTCG JSON), the icon set, shared art
web/       the React library, its Storybook and tests
kotlin/    the Compose library, its showcase, and the desktop and Android apps
rust/      the GPUI library, its gallery, and the comparison with the web
docs/      the site, for all three
scripts/   generators: tokens and icons into each library
```

No library owns the design. `tokens/` is the one place a colour, a duration or an icon is defined; `pnpm generate` writes it into each library, and CI fails if one has drifted from it (`pnpm generate:check`).

## Development

```sh
pnpm install
pnpm generate          # after changing tokens/
pnpm docs:dev          # the docs site

cd web && pnpm dev     # Storybook
cd kotlin && ./gradlew :desktopApp:run    # the showcase on the desktop
cd kotlin && ./gradlew :androidApp:installDebug
cd rust && cargo run -p zen-showcase      # the GPUI gallery
```

The GPUI library's engine is [its own repository](https://github.com/r1nzai/gpui), at the commit `rust/Cargo.toml` names. To change both together, build against a local clone, then push it, update the two `rev`s and let Cargo rewrite `Cargo.lock` (the patched build changes it too: don't commit that):

```sh
cargo run -p zen-showcase \
    --config 'patch."https://github.com/r1nzai/gpui".gpui.path="../../gpui/crates/gpui"' \
    --config 'patch."https://github.com/r1nzai/gpui".gpui_platform.path="../../gpui/crates/gpui_platform"'
```

## License

[MIT](LICENSE)
