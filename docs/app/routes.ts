import { index, route, type RouteConfig } from '@react-router/dev/routes';

import { PUBLIC } from './pages';

export default [
    index('routes/home.tsx'),
    route('showcase', 'routes/showcase.tsx'),
    route('showcase/music', 'routes/showcase-music.tsx'),
    route('components/:slug', 'routes/component.tsx'),
    ...(PUBLIC.includes('kotlin') || process.env.NODE_ENV !== 'production'
        ? [
              route('kotlin', 'routes/kotlin.tsx'),
              route('kotlin/showcase', 'routes/kotlin-showcase.tsx', { id: 'kotlin-showcase' }),
              route('kotlin/showcase/music', 'routes/kotlin-showcase.tsx', { id: 'kotlin-showcase-music' }),
              route('kotlin/components/:slug', 'routes/component.tsx', { id: 'kotlin-component' }),
          ]
        : []),
    route('gpui', 'routes/gpui.tsx'),
    route('sitemap.xml', 'routes/sitemap.ts'),
    route('llms.txt', 'routes/llms.ts'),
    route('llms-full.txt', 'routes/llms-full.ts'),
    route('docs/:file', 'routes/markdown.ts'),
    // Scenes for measuring Zen for GPUI against the web; never built into the site.
    ...(process.env.NODE_ENV === 'production' ? [] : [route('parity/:name', 'routes/parity.tsx')]),
    route('*', 'routes/not-found.tsx'),
] satisfies RouteConfig;
