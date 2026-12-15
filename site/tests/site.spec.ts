import {expect, test} from '@playwright/test';
import {deployment} from '../scripts/deployment.mjs';

const {base} = deployment();
const homeEn = base;
const homeZh = `${base}zh/`;
const docsEn = `${base}docs/`;
const docsZh = `${base}zh/docs/`;
const overviewEn = `${base}start/overview/`;
const overviewZh = `${base}zh/start/overview/`;

test('homepage pairs each declaration with the generated CRM screen', async ({page}) => {
  await page.goto(homeEn);
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await expect(page.locator('h1')).toHaveText('AppStruct');
  const panel = page.getByRole('tabpanel');
  const layoutHeight = () => panel.locator('.example-layout').evaluate(element => element.getBoundingClientRect().height);
  const codeOverflow = () => panel.locator('pre').evaluate(pre => pre.scrollWidth - pre.clientWidth);
  await expect(panel).toContainText('CloseTicketInput');
  await expect(panel.getByRole('img')).toHaveJSProperty('naturalWidth', 720);
  const workflowHeight = await layoutHeight();
  expect(await codeOverflow()).toBe(0);
  const workflow = page.getByRole('tab', {name: 'Ticket workflow'});
  await workflow.press('ArrowRight');
  await expect(page.getByRole('tab', {name: 'Dashboard'})).toHaveAttribute('aria-selected', 'true');
  await expect(panel).toContainText('urgent_open');
  await expect(panel.getByRole('img')).toHaveJSProperty('naturalWidth', 1440);
  expect(await layoutHeight()).toBe(workflowHeight);
  expect(await codeOverflow()).toBe(0);
  await workflow.click();
  await panel.getByRole('link', {name: /Trace the permissions/}).click();
  await expect(page).toHaveURL(`${base}agent/workflow/`);
});

test('Chinese homepage renders dedicated Chinese HTML page and switches cleanly', async ({page}) => {
  await page.goto(homeZh);
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
  await expect(page.locator('.intro')).toContainText('用 YAML 定义');
  await expect(page.getByRole('tab', {name: '工单工作流'})).toBeVisible();

  await page.getByRole('link', {name: 'Switch to English'}).click();
  await expect(page).toHaveURL(homeEn);
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');

  await page.getByRole('link', {name: 'Switch to Chinese'}).click();
  await expect(page).toHaveURL(homeZh);
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
});

test('header stays aligned from the homepage to the catalog and article', async ({page}, info) => {
  const headerPositions = () => page.locator('.site-header-inner, .brand-link, .header-actions').evaluateAll(elements =>
    elements.map(element => {
      const {left, right, top, height} = element.getBoundingClientRect();
      return {left, right, top, height};
    }),
  );
  await page.goto(homeEn);
  const homePositions = await headerPositions();
  if (info.project.name === 'mobile') {
    await page.getByRole('button', {name: 'Open menu'}).click();
    await page.getByRole('navigation', {name: 'Mobile navigation'}).getByRole('link', {name: 'Docs'}).click();
  } else {
    await page.getByRole('navigation', {name: 'Primary navigation'}).getByRole('link', {name: 'Docs'}).click();
  }
  await expect(page).toHaveURL(docsEn);
  await expect(page.getByRole('heading', {level: 1, name: 'Guides and technical reference'})).toBeVisible();
  expect(await headerPositions()).toEqual(homePositions);
  await page.getByRole('link', {name: 'Run your first app'}).click();
  await expect(page).toHaveURL(overviewEn);
  expect(await headerPositions()).toEqual(homePositions);
});

test('documentation renders source, contents, and adjacent pages', async ({page}, info) => {
  await page.goto(overviewEn);
  await expect(page.getByRole('heading', {level: 1, name: 'Overview and quick start'})).toBeVisible();
  await expect(page.locator('.prose')).toContainText('AppStruct compiles a declarative, multi-file YAML App Spec');
  await expect(page.getByRole('link', {name: /View source/})).toBeVisible();
  if (info.project.name !== 'mobile') {
    await expect(page.getByRole('navigation', {name: 'On this page'}).first()).toBeVisible();
    await expect(page.locator('.prose h2 .heading-anchor').first()).toBeAttached();
  } else {
    await expect(page.locator('.docs-nav-panel > summary')).toBeVisible();
    await expect(page.getByRole('navigation', {name: 'Documentation'}).getByRole('link', {name: 'Installation'})).toBeHidden();
    await page.locator('.docs-nav-panel > summary').click();
    await expect(page.getByRole('navigation', {name: 'Documentation'}).getByRole('link', {name: 'Installation'})).toBeVisible();
  }
  await expect(page.getByRole('navigation', {name: 'Adjacent pages'}).getByRole('link', {name: /Installation/})).toBeVisible();
});

test('documentation header stays available while reading', async ({page}) => {
  await page.goto(overviewEn);
  await page.evaluate(() => window.scrollTo(0, 1400));
  await expect(page.locator('#site-header')).not.toHaveClass(/is-hidden/);
  await expect(page.getByRole('button', {name: 'Search'})).toBeVisible();
});

test('search finds documentation by title', async ({page}) => {
  await page.goto(homeEn);
  await page.getByRole('button', {name: 'Search'}).click();
  const dialog = page.getByRole('dialog', {name: 'Search docs'});
  await dialog.getByRole('searchbox', {name: 'Search docs'}).fill('Migration lint');
  await expect(dialog.locator('a[href*="/delivery/migration-lint/"]')).toBeVisible();
});

test('full-text search opens a matching article in the current language', async ({page}) => {
  await page.goto(docsZh);
  await page.keyboard.press('/');
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('searchbox').fill('CloseTicketInput');
  const result = dialog.locator(`a[href="${base}zh/agent/workflow/"]`);
  await expect(result).toBeVisible();
  await result.click();
  await expect(page.locator('.prose')).toContainText('stale_plan');
  await page.getByRole('link', {name: 'Switch to English'}).click();
  await expect(page).toHaveURL(`${base}agent/workflow/`);
});

test('split topics link to independent pages with a matching current sidebar item', async ({page}) => {
  for (const [parent, topic] of [
    ['start/installation', 'start/create-project'], ['data/querying', 'data/aggregates'],
    ['delivery/deployment', 'delivery/review'], ['delivery/deployment', 'delivery/runtime'],
  ]) {
    await page.goto(`${base}zh/${parent}/`);
    const target = `${base}zh/${topic}/`;
    await page.locator(`.prose a[href="${target}"]`).first().click();
    await expect(page).toHaveURL(target);
    await expect(page.locator('.docs-group[open] a[aria-current]')).toHaveAttribute('href', target);
    await expect(page.locator('h1')).toHaveCount(1);
  }
});

test('article outline and copy controls work without shifting the page', async ({page, context}, info) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(`${base}zh/agent/workflow/`);
  const block = page.locator('.prose .code-block').first();
  await block.getByRole('button', {name: '复制'}).click();
  await expect(block.getByRole('button', {name: '已复制'})).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain('appstruct context Ticket.close');
  if (info.project.name === 'mobile') {
    await page.locator('.docs-nav-panel > summary').click();
    await page.locator('.docs-outline > summary').click();
    await expect(page.locator('.docs-nav-groups')).toBeHidden();
  }
  const link = page.locator('.docs-toc a').nth(1);
  await link.click();
  await expect(link).toHaveAttribute('aria-current', 'location');
  await expect(page.locator('.prose h2').nth(1)).toBeInViewport();
  if (info.project.name === 'mobile') await expect(page.locator('.docs-toc')).toBeHidden();
});

test('theme toggle persists preference across reload', async ({page}) => {
  await page.goto(homeEn);
  const root = page.locator('html');
  const before = await root.getAttribute('data-theme');
  await page.getByRole('button', {name: 'Toggle theme'}).click();
  const after = await root.getAttribute('data-theme');
  expect(after).not.toBe(before);
  await page.reload();
  await expect(root).toHaveAttribute('data-theme', after || '');
});

test('Chinese documentation renders dedicated ZH pages', async ({page}) => {
  await page.goto(overviewZh);
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
  await expect(page.getByRole('heading', {level: 1, name: '概览与快速开始'})).toBeVisible();
  await expect(page.locator('.prose')).toContainText('AppStruct 将多文件声明式 YAML App Spec 确定性编译为类型化中间表示（IR）');
  await page.goto(`${base}zh/start/installation/`);
  await expect(page.getByRole('heading', {level: 1, name: '安装'})).toBeVisible();
  await expect(page.locator('.prose')).toContainText('AppStruct 可以从源码检出安装。');
});

test('layouts do not overflow horizontally', async ({page}) => {
  for (const url of [homeEn, homeZh, docsEn, docsZh, overviewEn, overviewZh, `${base}delivery/runtime/`, `${base}zh/agent/workflow/`, `${base}data/aggregates/`]) {
    await page.goto(url);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(overflow).toBeLessThanOrEqual(1);
  }
});
