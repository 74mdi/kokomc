<script>
  import { onMount } from 'svelte';
  import { base } from '$app/paths';
  import { loadReleases, groupByOs, recommend, formatSize, formatDate } from '$lib/releases.js';

  let state = $state('loading');
  let latest = $state(null);
  let pick = $state(null);
  let error = $state('');
  let copied = $state('');

  onMount(async () => {
    try {
      const all = await loadReleases();
      latest = all[0] ?? null;
      if (latest) pick = recommend(latest.assets, navigator.userAgent, navigator.platform);
      state = latest ? 'ready' : 'empty';
    } catch (e) {
      error = e.message;
      state = 'error';
    }
  });

  async function copy(sha) {
    await navigator.clipboard?.writeText(sha);
    copied = sha;
    setTimeout(() => (copied = ''), 1400);
  }
</script>

<svelte:head>
  <title>Download - kokomc</title>
  <meta property="og:title" content="Download kokomc" />
  <meta property="og:image" content="https://7amdi.is-a.dev/kokomc/og/download.png" />
  <meta name="twitter:card" content="summary_large_image" />
</svelte:head>

<h1>Download</h1>

{#if state === 'loading'}
  <p class="state">Looking up the latest build.</p>
{:else if state === 'error'}
  <p class="state">Could not reach GitHub ({error}). The files are also on the <a href="https://github.com/74mdi/kokomc/releases">releases page</a>.</p>
{:else if state === 'empty'}
  <p class="state">No release yet. Check back soon.</p>
{:else}
  <p>
    Latest: <code>{latest.tag}</code>, {formatDate(latest.date)}.
    {#if latest.pre}<span class="warn">This is a pre-release.</span>{/if}
    <a href="{base}/changelog">What changed</a>
  </p>
  {#if pick}
    <p><a class="btn" href={pick.url}>Download for {pick.os === 'macos' ? 'macOS' : pick.os === 'windows' ? 'Windows' : 'Linux'}</a>
    <span class="dim">{pick.name}, {formatSize(pick.size)}</span></p>
  {/if}
  {#each groupByOs(latest.assets) as g}
    <div class="os">{g.label}</div>
    <ul class="files">
      {#each g.files as f}
        <li>
          <span class="nm"><a href={f.url}>{f.name}</a><small>{f.file}</small></span>
          <span class="sz">{formatSize(f.size)}</span>
          {#if f.sha256}
            <button class="sum" onclick={() => copy(f.sha256)}>{copied === f.sha256 ? 'copied' : 'copy sha256'}</button>
          {:else}<span></span>{/if}
        </li>
      {/each}
    </ul>
  {/each}
{/if}
