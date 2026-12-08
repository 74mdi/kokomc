<script>
  import { onMount } from 'svelte';
  import KLogo from './KLogo.svelte';

  let gone = $state(false);
  let leaving = $state(false);

  onMount(async () => {
    const start = performance.now();
    try { await document.fonts.ready; } catch {}
    const wait = Math.max(0, 700 - (performance.now() - start));
    setTimeout(() => {
      leaving = true;
      setTimeout(() => (gone = true), 450);
    }, wait);
  });
</script>

{#if !gone}
  <div class="loader" class:leaving aria-hidden="true">
    <KLogo size={96} draw />
    <div class="word">kokomc</div>
  </div>
{/if}
<noscript><style>.loader { display: none !important; }</style></noscript>

<style>
  .loader { position: fixed; inset: 0; z-index: 50; background: var(--bg); display: grid; place-content: center; justify-items: center; gap: var(--s4); transition: opacity 450ms var(--e-out); }
  .loader.leaving { opacity: 0; pointer-events: none; }
  .word { color: var(--ink3); font-size: var(--t-md); letter-spacing: 0.08em; }
</style>
