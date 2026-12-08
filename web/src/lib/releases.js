// Turns the GitHub releases API into rows for the download and changelog pages.
export const REPO = '74mdi/kokomc';
export const API = `https://api.github.com/repos/${REPO}/releases`;

// Order matters: the first match wins.
const KINDS = [
  [/setup\.exe$/i, { os: 'windows', arch: 'x64', name: 'Windows installer (.exe)', main: true }],
  [/windows.*\.zip$/i, { os: 'windows', arch: 'x64', name: 'Windows portable (.zip)' }],
  [/macos.*\.(tar\.gz|zip|dmg)$/i, { os: 'macos', arch: 'arm64', name: 'macOS, Apple Silicon', main: true }],
  [/x86_64\.AppImage$/i, { os: 'linux', arch: 'x64', name: 'Linux x86_64 (AppImage)', main: true }],
  [/aarch64\.AppImage$/i, { os: 'linux', arch: 'arm64', name: 'Linux ARM64 (AppImage)' }],
  [/amd64\.deb$/i, { os: 'linux', arch: 'x64', name: 'Debian and Ubuntu (.deb)' }],
  [/x86_64\.rpm$/i, { os: 'linux', arch: 'x64', name: 'Fedora and openSUSE (.rpm)' }],
  [/\.flatpak$/i, { os: 'linux', arch: 'x64', name: 'Flatpak bundle' }],
  [/^kokomc-linux-x86_64$/i, { os: 'linux', arch: 'x64', name: 'Linux x86_64 (single binary)' }],
  [/^SHA256SUMS\.txt$/, { os: 'other', arch: 'any', name: 'SHA256SUMS (all files)', sums: true }],
  [/^SHA256SUMS.*\.txt$/, { os: 'other', arch: 'any', name: 'Checksums per platform' }]
];

export const OS_LABEL = { windows: 'Windows', macos: 'macOS', linux: 'Linux', other: 'Checksums' };
export const OS_ORDER = ['windows', 'macos', 'linux', 'other'];

export function describe(asset) {
  for (const [re, k] of KINDS) if (re.test(asset.name)) return { ...k };
  return { os: 'other', arch: 'any', name: asset.name };
}

export function formatSize(bytes) {
  if (bytes >= 1e9) return (bytes / 1e9).toFixed(2) + ' GB';
  if (bytes >= 1e6) return (bytes / 1e6).toFixed(1) + ' MB';
  return Math.max(1, Math.round(bytes / 1e3)) + ' KB';
}

export function formatDate(iso) {
  return iso ? new Date(iso).toISOString().slice(0, 10) : '';
}

export function shape(release) {
  const assets = release.assets.map((a) => ({
    ...describe(a),
    file: a.name,
    url: a.browser_download_url,
    size: a.size,
    sha256: a.digest?.startsWith('sha256:') ? a.digest.slice(7) : null
  }));
  return {
    tag: release.tag_name,
    url: release.html_url,
    date: release.published_at,
    pre: release.prerelease,
    notes: release.body ?? '',
    assets
  };
}

export function groupByOs(assets) {
  return OS_ORDER.map((os) => ({ os, label: OS_LABEL[os], files: assets.filter((a) => a.os === os) })).filter(
    (g) => g.files.length
  );
}

// Best match for this visitor, or null when nothing fits (phones, BSD, ...).
export function recommend(assets, ua = '', platform = '') {
  const s = `${ua} ${platform}`;
  if (/android|iphone|ipad|ipod/i.test(s)) return null;
  let os = null;
  if (/win/i.test(platform) || /windows/i.test(ua)) os = 'windows';
  else if (/mac/i.test(platform) || /mac os/i.test(ua)) os = 'macos';
  else if (/linux|x11/i.test(s)) os = 'linux';
  if (!os) return null;
  return assets.find((a) => a.os === os && a.main) ?? null;
}

// One fetch per page view, cached for five minutes so a reload does not use up the API limit.
export async function loadReleases(fetchFn = fetch, store = globalThis.sessionStorage) {
  const key = 'kokomc-releases';
  try {
    const hit = JSON.parse(store?.getItem(key) ?? 'null');
    if (hit && Date.now() - hit.at < 300000) return hit.list;
  } catch {}
  const list = [];
  for (let page = 1; page <= 5; page++) {
    const res = await fetchFn(`${API}?per_page=100&page=${page}`, { headers: { Accept: 'application/vnd.github+json' } });
    if (!res.ok) throw new Error(`GitHub answered ${res.status}`);
    const chunk = await res.json();
    list.push(...chunk.filter((r) => !r.draft).map(shape));
    if (chunk.length < 100) break;
  }
  try {
    store?.setItem(key, JSON.stringify({ at: Date.now(), list }));
  } catch {}
  return list;
}

// Release notes are plain markdown: headings, "- " bullets and paragraphs. The title line
// and the old author credit line are left out; nothing is rendered as HTML.
export function parseNotes(text) {
  const out = [];
  for (const raw of String(text ?? '').split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || /^# /.test(line)) continue;
    if (/^Koko Launcher by /i.test(line)) continue;
    const h = /^#{2,6}\s+(.*)$/.exec(line);
    if (h) out.push({ t: 'h', text: h[1] });
    else if (/^[-*]\s+/.test(line)) out.push({ t: 'li', text: line.replace(/^[-*]\s+/, '') });
    else if (out.at(-1)?.t === 'p') out.at(-1).text += ' ' + line;
    else out.push({ t: 'p', text: line });
  }
  return out;
}
