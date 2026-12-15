import {trackSections} from './sections';

const copy = document.querySelector<HTMLTemplateElement>('#copy-button')!;
const anchor = document.querySelector<HTMLTemplateElement>('#heading-link')!;
document.querySelectorAll('.prose pre').forEach(block => {
  const wrapper = document.createElement('div');
  wrapper.className = 'code-block';
  block.replaceWith(wrapper);
  wrapper.append(block, copy.content.cloneNode(true));
});
document.querySelectorAll('.prose :is(h2,h3,h4)[id]').forEach(heading => {
  const link = anchor.content.firstElementChild!.cloneNode(true) as HTMLAnchorElement;
  link.href = `#${heading.id}`;
  heading.append(link);
});

const compact = matchMedia('(max-width: 1020px)');
const panels = document.querySelectorAll<HTMLDetailsElement>('.docs-nav-panel, .docs-outline');
function syncPanels() {
  for (const panel of panels) {
    panel.open = !compact.matches;
    if (compact.matches) panel.setAttribute('name', 'doc-panels');
    else panel.removeAttribute('name');
  }
}
syncPanels();
compact.addEventListener('change', syncPanels);
document.addEventListener('click', event => {
  if (!compact.matches || !(event.target instanceof Element)) return;
  if (!event.target.closest('.docs-chrome') || event.target.closest('a')) syncPanels();
});
document.addEventListener('keydown', event => {
  if (compact.matches && event.key === 'Escape' && !document.querySelector('dialog[open]')) {
    for (const panel of panels) {
      if (panel.open) panel.querySelector('summary')?.focus();
    }
    syncPanels();
  }
});
const sidebar = document.querySelector<HTMLElement>('.docs-sidebar')!;
const current = sidebar.querySelector<HTMLElement>('[aria-current="page"]')!;
if (!compact.matches && current.getBoundingClientRect().bottom > sidebar.getBoundingClientRect().bottom) {
  sidebar.scrollTop = current.offsetTop - sidebar.clientHeight / 2;
}
trackSections('.docs-toc');
