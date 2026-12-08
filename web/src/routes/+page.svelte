<script>
  import { base } from '$app/paths';
  import Mock from '$lib/Mock.svelte';
  import { reveal } from '$lib/reveal.js';

  const feats = [
    ['Java and Bedrock', 'Java instances with Fabric, Forge, NeoForge, Quilt and more. Bedrock through mcpelauncher with an APK you import.'],
    ['Offline first', 'Offline accounts work without signing in. Microsoft sign-in is optional.'],
    ['Mods and packs', 'Search Modrinth from the app. Import Prism and MultiMC instances, Modrinth packs and CurseForge packs (CurseForge needs your own API key).'],
    ['Backups', 'Back up one world, a whole instance with its mods, or the launcher settings. Each is one zip.'],
    ['One small file', 'A single native binary of about 20 MB. No runtime to install.'],
    ['A full command line', 'Everything in the window also runs from the terminal, with JSON output.']
  ];
</script>

<svelte:head>
  <title>kokomc</title>
  <meta name="description" content="A small, fast Minecraft launcher with a native window and a full command line." />
  <meta property="og:title" content="kokomc" />
  <meta property="og:description" content="A small, fast Minecraft launcher." />
  <meta property="og:image" content="https://7amdi.is-a.dev/kokomc/og/home.png" />
  <meta name="twitter:card" content="summary_large_image" />
  <link rel="icon" href="{base}/favicon.svg" />
</svelte:head>

<section class="hero">
  <h1 use:reveal>A small, fast Minecraft launcher.</h1>
  <p use:reveal={80}>Native window, full command line, and nothing you did not ask for. Free and open source.</p>
  <div class="actions" use:reveal={160}>
    <a class="btn" href="{base}/download">Download</a>
    <a class="btn quiet" href="{base}/changelog">Changelog</a>
  </div>
</section>

<div style="margin-top: var(--s7)" use:reveal><Mock /></div>

<h2 use:reveal>What it does</h2>
<ul class="feat">
  {#each feats as [title, text], i}
    <li use:reveal={i * 50}><b>{title}</b>{text}</li>
  {/each}
</ul>
