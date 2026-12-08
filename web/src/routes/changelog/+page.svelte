<script>
  import { onMount } from 'svelte';
  import { loadReleases, groupByOs, formatSize, formatDate, parseNotes } from '$lib/releases.js';

  let state = $state('loading');
  let list = $state([]);
  let error = $state('');

  onMount(async () => {
    try {
      list = await loadReleases();
      state = list.length ? 'ready' : 'empty';
    } catch (e) {
      error = e.message;
      state = 'error';
    }
  });
</script>

<svelte:head>
  <title>Changelog - kokomc</title>
  <meta property="og:title" content="kokomc changelog" />
  <meta property="og:image" content="https://7amdi.is-a.dev/kokomc/og/changelog.png" />
  <meta name="twitter:card" content="summary_large_image" />
</svelte:head>

<h1>Changelog</h1>
<p class="dim">Every version, read live from GitHub, with all of its builds.</p>

{#if state === 'loading'}
  <p class="state">Loading releases.</p>
{:else if state === 'error'}
  <p class="state">Could not reach GitHub ({error}). See the <a href="https://github.com/74mdi/kokomc/releases">releases page</a>.</p>
{:else if state === 'empty'}
  <p class="state">No releases yet.</p>
{:else}
  {#each list as r}
    <article class="rel">
      <header>
        <h2><a href={r.url}>{r.tag}</a></h2>
        <span class="dim">{formatDate(r.date)}</span>
        {#if r.pre}<span class="warn dim">pre-release</span>{/if}
      </header>
      <div class="notes">
        {#each parseNotes(r.notes) as n}
          {#if n.t === 'h'}<h3>{n.text}</h3>
          {:else if n.t === 'li'}<div class="li">{n.text}</div>
          {:else}<p>{n.text}</p>{/if}
        {/each}
      </div>
      <details>
        <summary>{r.assets.length} files</summary>
        {#each groupByOs(r.assets) as g}
          <div class="os">{g.label}</div>
          <ul class="files">
            {#each g.files as f}
              <li>
                <span class="nm"><a href={f.url}>{f.name}</a><small>{f.file}</small></span>
                <span class="sz">{formatSize(f.size)}</span>
                <span></span>
              </li>
            {/each}
          </ul>
        {/each}
      </details>
    </article>
  {/each}
{/if}

<style>
  .notes h3 { font-size: var(--t-base); font-weight: 400; color: var(--ink3); margin: var(--s4) 0 var(--s1); }
  .notes p { margin: var(--s1) 0; }
  .li { color: var(--ink2); padding-left: var(--s4); text-indent: calc(-1 * var(--s4)); margin: 4px 0; max-width: 80ch; }
  .li::before { content: '- '; color: var(--ink3); }
</style>
