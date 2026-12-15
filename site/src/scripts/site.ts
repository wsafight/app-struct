import {ui} from '../i18n';
import './search';

const text = ui[document.documentElement.dataset.lang === 'zh' ? 'zh' : 'en'];
const menu = document.querySelector<HTMLElement>('#mobile-menu')!;
const toggle = document.querySelector<HTMLButtonElement>('#menu-toggle')!;
const main = document.querySelector('main')!;
const footer = document.querySelector('footer')!;

function setMenu(open: boolean) {
  menu.hidden = !open;
  toggle.setAttribute('aria-expanded', String(open));
  toggle.title = open ? text.menuClose : text.menuOpen;
  toggle.setAttribute('aria-label', toggle.title);
  main.inert = footer.inert = open;
  document.body.classList.toggle('menu-open', open);
}

toggle.addEventListener('click', () => setMenu(menu.hasAttribute('hidden')));
menu.addEventListener('click', () => setMenu(false));
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && !menu.hidden && !document.querySelector('dialog[open]')) {
    setMenu(false);
    toggle.focus();
  }
});
matchMedia('(max-width: 980px)').addEventListener('change', () => setMenu(false));
document.querySelector('[data-theme-toggle]')?.addEventListener('click', () => {
  const root = document.documentElement;
  const theme = root.dataset.theme === 'dark' ? 'light' : 'dark';
  root.dataset.theme = theme;
  try { localStorage.setItem('appstruct-theme', theme); } catch {}
  document.querySelector('meta[name="theme-color"]')?.setAttribute('content', getComputedStyle(root).getPropertyValue('--bg').trim());
});
