import {href, pages} from '../catalog';

type SearchItem = {title: string; description: string; url: string};
type Pagefind = {
  search(query: string): Promise<{results: Array<{data(): Promise<{url: string; excerpt?: string}>}>}>;
};

const lang = document.documentElement.dataset.lang === 'zh' ? 'zh' : 'en';
const dialog = document.querySelector<HTMLDialogElement>('#search-dialog')!;
const input = dialog.querySelector<HTMLInputElement>('[data-search-input]')!;
const results = dialog.querySelector<HTMLElement>('[data-search-results]')!;
const empty = dialog.querySelector<HTMLElement>('[data-search-empty]')!;
const hint = dialog.querySelector<HTMLElement>('[data-search-hint]')!;
const catalog = pages.map(page => ({
  title: page.title[lang], description: page.description[lang], url: href(page.slug, lang),
}));
const byUrl = new Map(catalog.map(item => [item.url, item]));
const suggestions = ['start/overview', 'agent/workflow', 'database/preview', 'delivery/deployment']
  .map(slug => byUrl.get(href(slug, lang))!);
let index: Promise<Pagefind | undefined> | undefined;
let revision = 0;
let selected = -1;

function render(items: SearchItem[]) {
  selected = -1;
  results.replaceChildren();
  empty.hidden = items.length !== 0;
  hint.hidden = Boolean(input.value.trim());
  for (const item of items.slice(0, 8)) {
    const link = document.createElement('a');
    const title = document.createElement('strong');
    const description = document.createElement('small');
    link.href = item.url;
    title.textContent = item.title;
    description.textContent = item.description;
    link.append(title, description);
    results.append(link);
  }
}

async function search() {
  const latest = ++revision;
  const query = input.value.trim().toLowerCase();
  if (!query) return render(suggestions);
  const matches = catalog.filter(item => `${item.title} ${item.description}`.toLowerCase().includes(query));
  const items = new Map(matches.map(item => [item.url, item]));
  try {
    const pagefind = await index;
    if (pagefind && latest === revision) {
      const found = await pagefind.search(query);
      const entries = await Promise.all(found.results.slice(0, 12).map(result => result.data()));
      for (const entry of entries) {
        const path = new URL(entry.url, location.origin).pathname;
        const item = byUrl.get(path);
        if (!item || items.has(path)) continue;
        const description = entry.excerpt?.replace(/<[^>]+>/g, '') || item.description;
        items.set(path, {...item, description});
      }
    }
  } catch {
    index = undefined;
  }
  if (latest === revision) render([...items.values()]);
}

function openSearch() {
  dialog.showModal();
  input.focus();
  if (!import.meta.env.DEV) index ??= import(/* @vite-ignore */ dialog.dataset.pagefindUrl!).catch(() => undefined);
  void search();
}

document.querySelectorAll('[data-search-open]').forEach(button => button.addEventListener('click', openSearch));
dialog.querySelector('[data-search-close]')?.addEventListener('click', () => dialog.close());
dialog.addEventListener('click', event => { if (event.target === dialog) dialog.close(); });
document.addEventListener('keydown', event => {
  const shortcut = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k';
  if (shortcut || (event.key === '/' && !dialog.open && !(event.target instanceof HTMLInputElement))) {
    event.preventDefault();
    if (dialog.open) dialog.close();
    else openSearch();
  }
});
input.addEventListener('input', () => void search());
input.addEventListener('keydown', event => {
  const links = [...results.querySelectorAll('a')];
  if (event.isComposing || !links.length) return;
  if (event.key === 'Enter') {
    event.preventDefault();
    links[Math.max(selected, 0)].click();
  }
  if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
  event.preventDefault();
  const next = event.key === 'ArrowDown' ? selected + 1 : (selected < 0 ? -1 : selected - 1);
  selected = (next + links.length) % links.length;
  links.forEach((link, position) => link.classList.toggle('is-selected', position === selected));
  links[selected].scrollIntoView({block: 'nearest'});
});
