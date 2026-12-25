# Trilingual Documentation Site (Fumadocs + Next.js + Tailwind v4)

Added a static trilingual (`en` / `zh-cn` / `zh-tw`) documentation site under `site/` built with **Fumadocs** (`fumadocs-core` / `fumadocs-ui` / `fumadocs-mdx`), Next.js static export (`output: 'export'`), Tailwind CSS v4, Shiki, and Orama static search — matching the `sing-box.sagernet.org` visual and reference style and featuring the original `daeuniverse` white goose mascot icon.

## Summary

- `site/`: Fumadocs + Next.js static export configuration (`next.config.mjs`, `source.config.ts`, `sync-docs.mjs`, `src/app/`) and icon assets (`favicon.ico`, `favicon-16x16.png`, `favicon-32x32.png`, `apple-touch-icon.png`, `honk-box-icon-512.png`).
- Keeps `doc/{en,zh,zh-TW}/` and `doc/migration/{en,zh}/` as the single source of truth; `site/sync-docs.mjs` populates gitignored `site/content/docs/` at build time without modifying `doc/`.
- `.github/workflows/docs-site.yml`: builds and deploys `site/out` to GitHub Pages via official `actions/{configure-pages,upload-pages-artifact,deploy-pages}`.
