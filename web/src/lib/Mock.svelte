<script>
  import { onMount } from 'svelte';
  import KLogo from './KLogo.svelte';
  import { loadReleases } from './releases.js';

  const pages = ['instances', 'accounts', 'java', 'bedrock', 'activity', 'server', 'settings', 'about'];
  let page = $state('instances');
  let ver = $state('preview');

  onMount(async () => {
    try {
      const all = await loadReleases();
      const tag = all[0]?.tag_name;
      if (tag) ver = 'v' + tag.replace(/^v/, '');
    } catch {
      // feed unreachable: the mock stays labelled as a preview
    }
  });

  const rows = [
    { name: 'Survival', info: '1.21.1  Fabric  played 12h 40m' },
    { name: 'Old school', info: '1.8.9  Vanilla  played 3h 05m' },
    { name: 'Modpack test', info: '1.20.1  NeoForge  never played' }
  ];
</script>

<div class="win" role="img" aria-label="kokomc window, instances page">
  <div class="bar">
    <span class="brand"><KLogo size={16} /> kokomc</span>
    <span class="ctl"><span>min</span><span>max</span><span>close</span></span>
  </div>
  <div class="body">
    <nav>
      <div class="name">kokomc</div>
      {#each pages as p}
        <button class:on={page === p} onclick={() => (page = p)}>{p}</button>
      {/each}
      <div class="ver">{ver}</div>
    </nav>
    <section>
      {#if page === 'instances'}
        <h3>instances</h3>
        <div class="sub">3 instances</div>
        {#each rows as r}
          <div class="row">
            <div><div class="n">{r.name}</div><div class="i">{r.info}</div></div>
            <span class="play">play</span>
          </div>
        {/each}
      {:else if page === 'activity'}
        <h3>activity</h3>
        <div class="sub">total played 15 h 45 min across 3 instances</div>
        <div class="btns"><span>stop game</span><span>pause</span><span>retry last launch</span></div>
        <div class="empty">nothing running. Launches and downloads show up here.</div>
      {:else if page === 'settings'}
        <h3>settings</h3>
        <div class="line"><span>dark theme</span><b>on</b></div>
        <div class="line"><span>offline mode</span><b>off</b></div>
        <div class="line"><span>include pre-releases</span><b>on</b></div>
        <div class="btns"><span>back up settings</span></div>
      {:else if page === 'accounts'}
        <h3>accounts</h3>
        <div class="row"><div><div class="n">Steve</div><div class="i">offline</div></div><span class="play">use</span></div>
        <div class="empty">Offline accounts work without signing in. Microsoft sign-in is optional.</div>
      {:else}
        <h3>{page}</h3>
        <div class="empty">Open the app to see this page.</div>
      {/if}
    </section>
  </div>
</div>

<style>
  .win { border: 1px solid var(--line); background: var(--bg); max-width: 760px; margin: 0 auto; box-shadow: 0 24px 80px #0006; }
  .bar { display: flex; justify-content: space-between; align-items: center; height: 30px; padding: 0 var(--s3); background: var(--surface); color: var(--ink3); font-size: var(--t-sm); border-bottom: 1px solid var(--line); }
  .brand { display: flex; align-items: center; gap: var(--s2); }
  .ctl { display: flex; gap: var(--s5); }
  .body { display: grid; grid-template-columns: 180px 1fr; min-height: 340px; }
  nav { background: var(--surface); border-right: 1px solid var(--line); display: flex; flex-direction: column; padding: var(--s3) 0; }
  .name { padding: var(--s3) var(--s4); font-size: var(--t-lg); color: var(--ink); }
  nav button { all: unset; cursor: pointer; padding: 9px var(--s4); color: var(--ink2); font-size: var(--t-base); border-left: 2px solid transparent; transition: background var(--d-hover) var(--e-out), color var(--d-hover) var(--e-out); }
  nav button:hover { background: var(--surface2); color: var(--ink); }
  nav button.on { background: var(--surface2); color: var(--ink); border-left-color: var(--accent); }
  .ver { margin-top: auto; padding: var(--s3) var(--s4); color: var(--ink3); font-size: var(--t-sm); }
  section { padding: var(--s5); }
  h3 { margin: 0 0 var(--s1); font-weight: 400; font-size: var(--t-xl); color: var(--ink); }
  .sub { color: var(--ink3); font-size: var(--t-sm); margin-bottom: var(--s4); }
  .row { display: flex; justify-content: space-between; align-items: center; background: var(--surface); border: 1px solid var(--line); padding: var(--s2) var(--s3); margin-bottom: var(--s2); transition: background var(--d-hover) var(--e-out); }
  .row:hover { background: var(--surface2); }
  .n { color: var(--ink); }
  .i { color: var(--ink3); font-size: var(--t-sm); }
  .play { background: var(--accent); color: var(--on-accent); padding: 5px var(--s4); font-size: var(--t-sm); }
  .btns { display: flex; gap: var(--s2); margin: var(--s3) 0; }
  .btns span { border: 1px solid var(--line); background: var(--surface); padding: 5px var(--s3); font-size: var(--t-sm); color: var(--ink); }
  .empty { color: var(--ink3); font-size: var(--t-sm); margin-top: var(--s3); }
  .line { display: flex; justify-content: space-between; padding: var(--s2) 0; border-bottom: 1px solid var(--line); color: var(--ink2); }
  .line b { font-weight: 400; color: var(--accent); }
  @media (max-width: 640px) { .body { grid-template-columns: 1fr; } nav { flex-direction: row; flex-wrap: wrap; padding: 0; } .name, .ver { display: none; } }
</style>
