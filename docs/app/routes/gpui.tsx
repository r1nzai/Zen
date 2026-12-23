import { buttonVariants, Card, followSectionLink } from '@rinzai/zen';
import { Fragment } from 'react';
import { Link } from 'react-router';

import hello from '../../../rust/zen/examples/hello.rs?raw';
import { CodeCard } from '../components/code-block';
import { DocsLayout } from '../components/docs-layout';
import { ENGINE, GPUI_COMPONENTS, GPUI_DEPENDENCIES } from '../gpui';
import { componentPath } from '../pages';
import { seo } from '../seo';

export const meta = () =>
    seo({
        title: 'Zen for GPUI · Rust desktop components in dark glass',
        description:
            'Zen as a Rust library for GPUI, the GPU-drawn UI framework from Zed: the same dark-glass components as the React one, for desktop apps on Windows and Linux.',
        path: '/gpui/',
    });

const TOC = [
    { id: 'installation', label: 'Installation' },
    { id: 'usage', label: 'Usage' },
    { id: 'gallery', label: 'Gallery' },
    { id: 'platforms', label: 'Platforms' },
    { id: 'engine', label: 'The engine' },
    { id: 'components', label: 'Components' },
    { id: 'parts', label: 'Parts by themselves' },
];

const PARTS: [names: string[], about: string][] = [
    [['MenuPanel', 'DialogPanel'], 'a menu or a dialog drawn in place, for a window of its own.'],
    [['SelectButton', 'SelectPanel'], 'a Select’s field and its list, for an app that opens the list.'],
    [['PopupPanel', 'TooltipCard', 'ToastCard'], 'the glass of a popup, a tooltip or a toast.'],
    [['FieldFrame'], 'a text field’s box around an editor of your own.'],
    [['PageTab'], 'a tab of the app’s open pages, as a browser’s.'],
    [['ColumnHead', 'ItemHighlight', 'Scrollbars'], 'headings, highlights and scrollbars for a long list you draw.'],
    [['ProgressBar'], 'a thin bar for how far a job is.'],
];

const LINK = 'text-primary underline-offset-4 hover:underline';

export default function Gpui() {
    return (
        <DocsLayout toc={TOC}>
            <header className="mb-16 flex flex-col gap-5">
                <h1 className="text-aurora text-5xl lg:text-6xl">Zen for GPUI</h1>
                <p className="text-muted-foreground mt-0! max-w-2xl text-lg leading-relaxed">
                    The same components in Rust, for desktop apps: {GPUI_COMPONENTS.length} of them, drawn on the GPU
                    with GPUI and built to look and behave as the React library does. No browser and no runtime
                    underneath.
                </p>
                <div className="flex flex-wrap gap-3">
                    <a href="#installation" onClick={followSectionLink} className={buttonVariants()}>
                        Get started
                    </a>
                    <a href={ENGINE} className={buttonVariants({ variant: 'outline' })}>
                        The engine on GitHub
                    </a>
                </div>
            </header>

            <div className="flex flex-col gap-14">
                <section className="flex flex-col gap-4">
                    <h2 id="installation">Installation</h2>
                    <p>
                        Zen for GPUI installs from GitHub; it isn&rsquo;t on crates.io. Add it with the GPUI it&rsquo;s
                        built on:
                    </p>
                    <CodeCard lang="toml" code={GPUI_DEPENDENCIES} />
                    <p>
                        Copy all three lines as they are. A <code>gpui</code> from crates.io, or another{' '}
                        <code>rev</code>, is a different library to Cargo, and Zen&rsquo;s components won&rsquo;t fit in
                        it.
                    </p>
                    <p>On Debian and Ubuntu, building needs a few system libraries:</p>
                    <CodeCard
                        lang="shell"
                        code="sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig-dev"
                    />
                </section>

                <section className="flex flex-col gap-4">
                    <h2 id="usage">Usage</h2>
                    <p>
                        Call <code>zen::init</code> once, before the first window: it brings Geist and the dark theme.
                        Components are built as GPUI&rsquo;s own elements are, and take its style methods.
                    </p>
                    <CodeCard lang="rust" code={hello} />
                    <p>
                        What holds state takes an id, as <code>Button</code> and <code>Input</code> do here.{' '}
                        <code>set_locale</code> sets the language, numbers and dates.
                    </p>
                    <p>
                        <code>set_theme</code> changes the theme. A few settings make every colour, the same ones as on
                        the web, and <code>ThemeToggle</code> keeps them when it switches between dark and light:
                    </p>
                    <CodeCard
                        lang="rust"
                        code={`
let settings = ThemeSettings::default()
    .preset(ThemePreset::Ocean)
    .contrast(ThemeContrast::High);
set_theme(cx, Theme::from_settings(settings, true));`}
                    />
                    <p>
                        <code>Icon::new</code> draws one of Zen&rsquo;s icons, and <code>Icon::path</code> an SVG of
                        your own, by its path in the app&rsquo;s <code>AssetSource</code>. Whatever takes an icon takes
                        either.
                    </p>
                </section>

                <section className="flex flex-col gap-4">
                    <h2 id="gallery">Gallery</h2>
                    <p>Every component, to look at and use, in one app:</p>
                    <CodeCard
                        lang="shell"
                        code={`
git clone https://github.com/r1nzai/Zen
cd Zen/rust
cargo run --release -p zen-showcase`}
                    />
                </section>

                <section className="flex flex-col gap-4">
                    <h2 id="platforms">Platforms</h2>
                    <ul className="text-muted-foreground flex list-disc flex-col gap-2 pl-5">
                        <li>Windows: everything works, and it&rsquo;s compared with the web pixel by pixel.</li>
                        <li>
                            Linux, on Wayland and X11: it passes its tests, but has been used less than on Windows.
                            Touch gestures are Windows only.
                        </li>
                        <li>
                            macOS: not ready. The engine doesn&rsquo;t draw glass&rsquo;s blur or faded layers there
                            yet, and nothing has been tried on a Mac.
                        </li>
                        <li>Right-to-left layouts aren&rsquo;t supported yet, on any of them.</li>
                    </ul>
                </section>

                <section className="flex flex-col gap-4">
                    <h2 id="engine">The engine</h2>
                    <p>
                        Zen runs on{' '}
                        <a href={ENGINE} className={LINK}>
                            its own fork of GPUI
                        </a>
                        , the framework{' '}
                        <a href="https://zed.dev" className={LINK}>
                            Zed
                        </a>{' '}
                        is built with. The fork adds what the look needs, drawn as a browser draws it: blur behind
                        glass, radial gradients, masks, transitions, letter-spacing and zoomed content. It works without
                        Zen too;{' '}
                        <a href={`${ENGINE}/blob/zen/CHANGES.md`} className={LINK}>
                            CHANGES.md
                        </a>{' '}
                        lists what&rsquo;s different.
                    </p>
                </section>

                <section className="flex flex-col gap-4">
                    <h2 id="components">Components</h2>
                    <p>
                        They look and behave as on the web, so each links to its page there. The code on those pages is
                        React; for Rust, see each component in the{' '}
                        <a href="https://github.com/r1nzai/Zen/tree/master/rust/showcase/src" className={LINK}>
                            gallery&rsquo;s source
                        </a>
                        .
                    </p>
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {GPUI_COMPONENTS.map((c) => (
                            <Link
                                key={c.slug}
                                to={componentPath(c.slug)}
                                className="group focus-visible:ring-glow/50 rounded-xl outline-hidden focus-visible:ring-2"
                            >
                                <Card className="group-hover:bg-card/90 h-full transition-colors">
                                    <p className="mt-0! font-semibold tracking-tight">{c.title}</p>
                                    <p className="text-muted-foreground mt-1! text-sm leading-6">{c.description}</p>
                                </Card>
                            </Link>
                        ))}
                    </div>
                </section>

                <section className="flex flex-col gap-4">
                    <h2 id="parts">Parts by themselves</h2>
                    <p>
                        A desktop app often opens a menu in a window of its own, or keeps the keys of a list itself. For
                        that, the look of a component comes without its behaviour. The gallery shows them under
                        &ldquo;Parts by themselves&rdquo;.
                    </p>
                    <ul className="text-muted-foreground flex list-disc flex-col gap-2 pl-5">
                        {PARTS.map(([names, about]) => (
                            <li key={names[0]}>
                                {names.map((name, i) => (
                                    <Fragment key={name}>
                                        {i > 0 && ', '}
                                        <code>{name}</code>
                                    </Fragment>
                                ))}
                                : {about}
                            </li>
                        ))}
                    </ul>
                    <p>
                        <code>element</code>, on most controls, adds your own keys, handlers and accessibility to what
                        they draw, and <code>focusable(false)</code> leaves the keyboard where it is.
                    </p>
                </section>
            </div>
        </DocsLayout>
    );
}
