// Svelte action: fade and lift an element into place once it scrolls into view.
export function reveal(node, delay = 0) {
  if (typeof IntersectionObserver === 'undefined' || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  node.classList.add('rv');
  node.style.transitionDelay = `${delay}ms`;
  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (e.isIntersecting) {
          node.classList.add('rv-in');
          io.unobserve(node);
        }
      }
    },
    { rootMargin: '0px 0px -8% 0px' }
  );
  io.observe(node);
  return { destroy: () => io.disconnect() };
}
