<script>
  import { base } from '$app/paths';
  import { page } from '$app/state';
</script>

<svelte:head><title>{page.status} - kokomc</title></svelte:head>

<section class="lost">
  <div class="code">{page.status}</div>
  <h1>{page.status === 404 ? 'No page here.' : 'Something broke.'}</h1>
  <p>
    {page.status === 404
      ? 'The link may be old, or the address has a typo.'
      : page.error?.message ?? 'Try again in a minute.'}
  </p>
  <p><a class="btn" href="{base}/">Back to the start</a> <a class="btn quiet" href="{base}/download">Downloads</a></p>
</section>

<style>
  .lost { padding-top: var(--s7); }
  .code { color: var(--ink3); font-size: 96px; line-height: 1; letter-spacing: -0.04em; animation: drift 900ms var(--e-out) both; }
  @keyframes drift { from { opacity: 0; transform: translateY(12px); } to { opacity: 1; transform: none; } }
  @media (prefers-reduced-motion: reduce) { .code { animation: none; } }
</style>
