// Draws the social preview images (1200x630) in the site's own style. The latest
// version comes from GitHub when reachable; the build still works offline.
import { Resvg } from '@resvg/resvg-js';
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const font = fileURLToPath(new URL('../static/PaperMono-Regular.ttf', import.meta.url));
const outDir = fileURLToPath(new URL('../static/og/', import.meta.url));
mkdirSync(outDir, { recursive: true });

let version = '';
try {
  const res = await fetch('https://api.github.com/repos/74mdi/kokomc/releases?per_page=1', {
    headers: { Accept: 'application/vnd.github+json' },
    signal: AbortSignal.timeout(8000)
  });
  if (res.ok) version = (await res.json())[0]?.tag_name ?? '';
} catch {}

const esc = (s) => s.replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]);
const pages = {
  home: ['A small, fast Minecraft launcher.', 'Native window. Full command line.'],
  download: ['Download kokomc', version ? `Latest build: ${version}` : 'Windows, macOS and Linux'],
  changelog: ['Changelog', version ? `Latest: ${version}` : 'Every version, with all of its builds']
};

const svg = (title, line) => `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">
<rect width="1200" height="630" fill="#111110"/>
<rect x="0" y="0" width="1200" height="630" fill="none" stroke="#ffffff14" stroke-width="2"/>
<g transform="translate(80 80) scale(1.2)"><path fill="#f2f2f0" d="M30 20 L44 20 L44 80 L30 80 Z M43 46 L70 20 L85 20 L43 62 Z M43 54 L70 80 L85 80 L43 38 Z"/></g>
<text x="232" y="168" font-family="Paper Mono" font-size="40" fill="#9a9a97">kokomc</text>
<text x="80" y="390" font-family="Paper Mono" font-size="68" fill="#f2f2f0">${esc(title)}</text>
<text x="80" y="460" font-family="Paper Mono" font-size="32" fill="#8fb4e8">${esc(line)}</text>
<text x="80" y="570" font-family="Paper Mono" font-size="24" fill="#6b6b69">7amdi.is-a.dev/kokomc</text>
</svg>`;

for (const [name, [title, line]] of Object.entries(pages)) {
  const png = new Resvg(svg(title, line), {
    font: { fontFiles: [font], loadSystemFonts: false, defaultFontFamily: 'Paper Mono' }
  })
    .render()
    .asPng();
  writeFileSync(`${outDir}${name}.png`, png);
}
console.log('og images written', version || '(no version)');
