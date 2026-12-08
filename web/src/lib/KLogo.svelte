<script>
  let { size = 24, draw = false } = $props();
</script>

<svg class="k" class:draw width={size} height={size} viewBox="0 0 100 100" aria-hidden="true">
  <path class="stem" d="M30 20 L44 20 L44 80 L30 80 Z" />
  <path class="arm a1" d="M43 46 L70 20 L85 20 L43 62 Z" />
  <path class="arm a2" d="M43 54 L70 80 L85 80 L43 38 Z" />
</svg>

<style>
  .k { display: block; fill: var(--ink); }
  .draw .stem { transform-origin: 37px 80px; animation: grow 520ms var(--e-out) both; }
  .draw .arm { animation: fade 420ms var(--e-out) both; }
  .draw .a1 { animation-delay: 320ms; }
  .draw .a2 { animation-delay: 420ms; }
  @keyframes grow { from { transform: scaleY(0); } to { transform: scaleY(1); } }
  @keyframes fade { from { opacity: 0; } to { opacity: 1; } }
  @media (prefers-reduced-motion: reduce) { .draw .stem, .draw .arm { animation: none; } }
</style>
