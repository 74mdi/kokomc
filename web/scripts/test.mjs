// Plain node tests for the pure helpers in src/lib/releases.js. Run: npm test
import test from 'node:test';
import assert from 'node:assert/strict';
import { describe, recommend, parseNotes, formatSize, groupByOs } from '../src/lib/releases.js';

test('assets are named by platform', () => {
  assert.equal(describe({ name: 'kokomc-0.0.14-setup.exe' }).os, 'windows');
  assert.equal(describe({ name: 'kokomc-macos-arm64.tar.gz' }).os, 'macos');
  assert.equal(describe({ name: 'kokomc_0.0.14_amd64.deb' }).os, 'linux');
  assert.equal(describe({ name: 'SHA256SUMS.txt' }).sums, true);
  assert.equal(describe({ name: 'SHA256SUMS-linux-x86_64.txt' }).os, 'other');
});

test('recommend picks one main build per system and nothing on phones', () => {
  const assets = ['kokomc-0.0.14-setup.exe', 'kokomc-macos-arm64.tar.gz', 'kokomc-0.0.14-x86_64.AppImage'].map((name) => ({
    name,
    ...describe({ name })
  }));
  assert.match(recommend(assets, 'Mozilla/5.0 (Windows NT 10.0)', 'Win32').name, /Windows/);
  assert.match(recommend(assets, 'Mozilla/5.0 (Macintosh; Intel Mac OS X)', 'MacIntel').name, /macOS/);
  assert.match(recommend(assets, 'Mozilla/5.0 (X11; Linux x86_64)', 'Linux x86_64').name, /Linux/);
  assert.equal(recommend(assets, 'Mozilla/5.0 (iPhone)', 'iPhone'), null);
});

test('notes: headings, bullets, paragraphs; title and credit lines dropped', () => {
  const rows = parseNotes('# kokomc 1 (pre-release)\n\nKoko Launcher by someone (x)\nFirst line\ncontinues.\n\n## Fixed\n\n- one\n- two');
  assert.deepEqual(rows, [
    { t: 'p', text: 'First line continues.' },
    { t: 'h', text: 'Fixed' },
    { t: 'li', text: 'one' },
    { t: 'li', text: 'two' }
  ]);
});

test('sizes and grouping', () => {
  assert.equal(formatSize(40_000), '40 KB');
  assert.equal(formatSize(12_500_000), '12.5 MB');
  const g = groupByOs([{ os: 'linux' }, { os: 'windows' }, { os: 'other' }]);
  assert.deepEqual(g.map((x) => x.os), ['windows', 'linux', 'other']);
});
