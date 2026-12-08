<script>
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import '$lib/tokens.css';
  import '$lib/site.css';
  import KLogo from '$lib/KLogo.svelte';
  import Loader from '$lib/Loader.svelte';

  let { children } = $props();
  const at = (p) => (page.url.pathname.replace(/\/$/, '') === `${base}${p}`.replace(/\/$/, '') ? 'page' : undefined);
</script>

<Loader />
<header>
  <a class="brand" href="{base}/"><KLogo size={20} /> kokomc</a>
  <nav class="top">
    <a href="{base}/download" aria-current={at('/download')}>download</a>
    <a href="{base}/changelog" aria-current={at('/changelog')}>changelog</a>
    <a href="https://github.com/74mdi/kokomc">source</a>
  </nav>
</header>
<main>{@render children()}</main>
<footer>
  Inspired by <a href="https://prismlauncher.org">Prism Launcher</a>. MIT license. Not affiliated with Mojang or
  Microsoft.
</footer>
