// The two motions CSS can't do alone (styles/motion.css): menus that grow from the click that
// opened them, and buttons marked data-magnetic that lean toward the pointer.
let last: { x: number; y: number } | null = null;

function placeOrigin(menu: HTMLElement) {
  if (!last || menu.dataset.kwOrigin) return;
  const r = menu.getBoundingClientRect();
  const x = Math.min(Math.max(last.x - r.left, 0), r.width);
  const y = Math.min(Math.max(last.y - r.top, 0), r.height);
  menu.style.setProperty('--kw-origin', `${Math.round(x)}px ${Math.round(y)}px`);
  menu.dataset.kwOrigin = '';
}

function lean(e: PointerEvent) {
  const t = e.target instanceof Element ? (e.target.closest('[data-magnetic]') as HTMLElement | null) : null;
  (e.currentTarget as Document).querySelectorAll<HTMLElement>('[data-magnetic][style*="--kw-mx"]').forEach((b) => {
    if (b !== t) for (const v of ['--kw-mx', '--kw-my', '--kw-mx2', '--kw-my2']) b.style.removeProperty(v);
  });
  if (!t || e.pointerType !== 'mouse') return;
  const r = t.getBoundingClientRect();
  const dx = (e.clientX - (r.left + r.width / 2)) / (r.width / 2);
  const dy = (e.clientY - (r.top + r.height / 2)) / (r.height / 2);
  t.style.setProperty('--kw-mx', `${(dx * 3).toFixed(1)}px`);
  t.style.setProperty('--kw-my', `${(dy * 2).toFixed(1)}px`);
  t.style.setProperty('--kw-mx2', `${(dx * 2).toFixed(1)}px`);
  t.style.setProperty('--kw-my2', `${(dy * 1.5).toFixed(1)}px`);
}

export function startMotion(doc: Document = document) {
  doc.addEventListener('pointerdown', (e) => (last = { x: e.clientX, y: e.clientY }), true);
  doc.addEventListener('keydown', () => (last = null), true);
  doc.addEventListener('pointermove', lean, { passive: true });
  new MutationObserver((muts) => {
    for (const m of muts)
      for (const n of m.addedNodes) {
        if (!(n instanceof HTMLElement)) continue;
        if (n.getAttribute('role') === 'menu') placeOrigin(n);
        n.querySelectorAll<HTMLElement>('[role="menu"]').forEach(placeOrigin);
      }
  }).observe(doc.body, { childList: true, subtree: true });
}
