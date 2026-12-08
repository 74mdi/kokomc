# kokomc site

SvelteKit with adapter-static. Served at https://7amdi.is-a.dev/kokomc/ from GitHub Pages.
`.github/workflows/site.yml` builds it with `BASE_PATH=/kokomc` on every push that touches `web/` or `tokens.json`, and again when a release is published.

- `scripts/tokens.mjs` writes `src/lib/tokens.css` from the app's `tokens.json`, so the site and the app share colours, sizes and motion.
- `scripts/og.mjs` draws the social preview images in `static/og/` (home, download, changelog). It reads the latest tag from GitHub, which is why a published release triggers a rebuild.
- `scripts/test.mjs` tests the helpers in `src/lib/releases.js` (`npm test`).
- `src/lib/releases.js` reads every release from the GitHub API in the browser and groups the files by system. Nothing about versions is stored in the site.
- Pages: `src/routes/+page.svelte` (home), `download/+page.svelte`, `changelog/+page.svelte`, `+error.svelte` (404 and errors), `+layout.svelte`, `+layout.js`.
- `src/lib/Mock.svelte` is the app window on the home page, `KLogo.svelte` the logo, `Loader.svelte` the loading screen, `reveal.js` the scroll animation, `site.css` the styles, `PaperMono-Regular.ttf` the font.
- `src/app.html`, `svelte.config.js`, `vite.config.js`, `package.json` and `package-lock.json` are the SvelteKit setup; `static/favicon.svg` and `static/robots.txt` are copied as they are.

Build: `npm install && BASE_PATH=/kokomc npm run build`. The build folder is `build/`.
Untested on a real deploy until the Pages source is switched to GitHub Actions.
