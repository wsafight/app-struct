# AppStruct site

The documentation site is a static Astro application. Its page catalog lives in
`scripts/catalog.mjs`; `scripts/prepare.mjs` imports the repository Markdown into Astro content
collections and rewrites repository-relative links for the deployed site. English pages use the
source Markdown; Chinese pages use the matching `*.zh-CN.md` translation.

## Maintain the guides

- Keep a pair of task-oriented Markdown sources in `docs/`. The introduction uses `quick-start.md` and `quick-start.zh-CN.md`, not the repository README.
- Register the group, stable slug, titles and descriptions in `scripts/catalog.mjs`. Entry order controls sidebar and adjacent-page navigation. Use relative Markdown links rather than hard-coded deployment paths.
- The homepage uses `starters/b2b-crm-ticketing` and screenshots from the CRM browser test on a temporary database. Review `CompilerExample.astro` and `public/*.webp` together when changing the examples.
- `.generated/docs/` and `public/source/` are generated. Rerun preparation or restart the dev server after editing source Markdown. Development search matches titles and descriptions. Built sites also search full text with Pagefind.

## Local verification

```bash
pnpm install --frozen-lockfile
pnpm run dev
```

The development server listens on `http://127.0.0.1:4321`. Type checks, Playwright tests, and
link checks stay local. GitHub Actions only builds the static site and deploys GitHub Pages:

```bash
pnpm run check
pnpm run build
pnpm exec playwright install chromium
pnpm test
```

Set `PLAYWRIGHT_CHROMIUM_PATH` to use an existing Chromium executable. Use the same `DOCS_BASE` for building and testing.
`DOCS_SITE` overrides the canonical origin and `DOCS_BASE` overrides the deployment path. Without
those variables, the Pages workflow derives the project path from `GITHUB_REPOSITORY`.

中文说明见 [README.zh-CN.md](README.zh-CN.md)。
