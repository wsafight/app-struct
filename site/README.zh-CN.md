# AppStruct 文档站点

文档站点是一个静态 Astro 应用。页面目录在 `scripts/catalog.mjs`；`scripts/prepare.mjs` 会把仓库中的 Markdown 导入 Astro content collections，并把仓库相对链接改写为站点链接。英文页面使用原文 Markdown，中文页面使用对应的 `*.zh-CN.md` 译文。

## 维护文档

- 在仓库的 `docs/` 中按任务维护一对中英文源文件。快速开始使用 `quick-start.md` 和 `quick-start.zh-CN.md`，不再导入仓库首页。
- 在 `scripts/catalog.mjs` 中设置分组、稳定的 `slug`、标题和摘要。条目顺序决定侧栏和上一篇、下一篇。跨页链接使用相对 Markdown 路径，不要硬编码站点前缀。
- 首页示例取自 `starters/b2b-crm-ticketing`，截图来自临时数据库上的 CRM 浏览器验收。示例变更时同步核对 `CompilerExample.astro` 和 `public/*.webp`。
- `.generated/docs/` 和 `public/source/` 是生成目录。修改源文件后重新运行准备脚本或重启开发服务。开发模式按标题和摘要搜索，构建后的站点支持 Pagefind 全文搜索。

## 本地验证

```bash
pnpm install --frozen-lockfile
pnpm run dev
```

开发服务器监听 `http://127.0.0.1:4321`。类型检查、Playwright 测试和链接检查都在本地运行。GitHub Actions 只构建静态站点并部署 GitHub Pages：

```bash
pnpm run check
pnpm run build
pnpm exec playwright install chromium
pnpm test
```

已有 Chromium 时可通过 `PLAYWRIGHT_CHROMIUM_PATH` 指定可执行文件。`DOCS_SITE` 覆盖规范站点 origin，`DOCS_BASE` 覆盖部署路径，构建和测试应传入相同的值。未设置这些变量时，Pages 工作流会根据 `GITHUB_REPOSITORY` 推导路径。
