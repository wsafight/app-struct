export function trackSections(selector: string) {
  const nav = document.querySelector<HTMLElement>(selector);
  if (!nav) return;
  const links = [...nav.querySelectorAll('a')];
  const sections = links.map(link => document.getElementById(decodeURIComponent(link.hash.slice(1)))!);
  let active: HTMLAnchorElement | undefined;
  function update() {
    const index = sections.findLastIndex(section => section.getBoundingClientRect().top <= 145);
    const current = links[Math.max(index, 0)];
    if (!current || active === current) return;
    active?.removeAttribute('aria-current');
    active = current;
    active.setAttribute('aria-current', 'location');
    const container = current.closest<HTMLElement>('.index-links, .docs-toc-stack');
    if (!container) return;
    const bounds = container.getBoundingClientRect();
    const rect = current.getBoundingClientRect();
    if (rect.top < bounds.top || rect.bottom > bounds.bottom) container.scrollTop += rect.top - bounds.top - bounds.height / 2;
    if (rect.left < bounds.left || rect.right > bounds.right) container.scrollLeft += rect.left - bounds.left;
  }
  update();
  window.addEventListener('scroll', update, {passive: true});
  window.addEventListener('resize', update);
}
