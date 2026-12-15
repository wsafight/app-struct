export const groups = [
  {id: 'start', label: {en: 'Getting started', zh: '开始使用'}},
  {id: 'agent', label: {en: 'AI coding agents', zh: 'AI 编程助手'}},
  {id: 'database', label: {en: 'Existing PostgreSQL', zh: '已有 PostgreSQL'}},
  {id: 'data', label: {en: 'Data and queries', zh: '建模与查询'}},
  {id: 'application', label: {en: 'Application design', zh: '应用开发'}},
  {id: 'platform', label: {en: 'Platform modules', zh: '平台模块'}},
  {id: 'delivery', label: {en: 'Build and release', zh: '构建与发布'}},
  {id: 'operations', label: {en: 'Operations', zh: '生产运维'}},
  {id: 'project', label: {en: 'Project reference', zh: '项目参考'}},
];

export const pages = [
  {
    source: 'docs/quick-start.md', slug: 'start/overview', group: 'start',
    title: {en: 'Overview and quick start', zh: '概览与快速开始'},
    description: {en: 'Run the SaaS demo with Docker Compose and find the files you own.', zh: '用 Docker Compose 运行 SaaS 示例，了解项目里哪些文件可以修改。'},
  },
  {
    source: 'docs/installation.md', slug: 'start/installation', group: 'start',
    title: {en: 'Installation', zh: '安装'},
    description: {en: 'Set up a Dev Container or build the CLI from source.', zh: '配置 Dev Container 或从源码构建 CLI。'},
  },
  {
    source: 'docs/create-project.md', slug: 'start/create-project', group: 'start',
    title: {en: 'Create a project', zh: '创建项目'},
    description: {en: 'Choose a template, configure PostgreSQL and start the local API and Web app.', zh: '选择模板和数据库，在本地启动 API 和 Web 应用。'},
  },
  {
    source: 'docs/cli.md', slug: 'start/cli', group: 'start',
    title: {en: 'CLI reference', zh: 'CLI 命令速查'},
    description: {en: 'Look up commands by task and check what they change.', zh: '按任务查命令，区分只读检查、文件写入和数据库变更。'},
  },
  {
    source: 'docs/release-install.md', slug: 'start/release-install', group: 'start',
    title: {en: 'Release installers', zh: '安装发布版 CLI'},
    description: {en: 'Verify and install a versioned CLI on macOS, Linux or Windows.', zh: '在 macOS、Linux 或 Windows 校验并安装指定版本。'},
  },
  {
    source: 'docs/upgrading.md', slug: 'start/upgrading', group: 'start',
    title: {en: 'Upgrading', zh: '升级'},
    description: {en: 'Upgrade the CLI, project lock, generated artifacts, and database safely.', zh: '安全升级 CLI、项目锁、生成物与数据库。'},
  },

  {
    source: 'docs/agent-workflow.md', slug: 'agent/workflow', group: 'agent',
    title: {en: 'Change a ticket rule', zh: '修改工单规则'},
    description: {en: 'Trace Ticket.close with context, compare a plan and test the result.', zh: '用 context 定位 Ticket.close，用 plan 审查变更，再验证运行结果。'},
  },
  {
    source: 'docs/mcp.md', slug: 'agent/mcp', group: 'agent',
    title: {en: 'MCP tools', zh: '接入 MCP'},
    description: {en: 'Connect an agent to a project and distinguish read-only tools from file writes.', zh: '连接 Agent 和项目，区分只读检查和文件写入。'},
  },
  {
    source: 'docs/access-preview.md', slug: 'application/access-preview', group: 'agent',
    title: {en: 'Permission preview', zh: '权限预览'},
    description: {en: 'Explain declared resource and field permissions without writes.', zh: '只读解释资源及字段权限。'},
  },

  {
    source: 'docs/database-preview.md', slug: 'database/preview', group: 'database',
    title: {en: 'Read-only preview', zh: '只读预览'},
    description: {en: 'Inspect selected PostgreSQL columns and import a catalog draft.', zh: '限定 PostgreSQL 预览字段并选择要导入的表。'},
  },
  {
    source: 'docs/existing-database.md', slug: 'start/existing-database', group: 'database',
    title: {en: 'Import and baseline', zh: '导入与迁移基线'},
    description: {en: 'Review db pull, check write prerequisites and register a matching schema.', zh: '审查 db pull 草稿，检查写入条件，登记匹配的迁移基线。'},
  },
  {
    source: 'docs/migration-lint.md', slug: 'delivery/migration-lint', group: 'database',
    title: {en: 'Migration lint', zh: '迁移检查'},
    description: {en: 'Review destructive, locking, and unsafe schema changes before shipping.', zh: '在交付前审查破坏性、锁表和不安全的 Schema 变更。'},
  },

  {
    source: 'docs/scalar-values.md', slug: 'data/scalar-values', group: 'data',
    title: {en: 'Scalar values', zh: '标量值'},
    description: {en: 'Lossless values and datetime controls across Rust, JSON, and TypeScript.', zh: '在 Rust、JSON 与 TypeScript 间保持无损值和日期时间控制。'},
  },
  {
    source: 'docs/schema-indexes.md', slug: 'data/indexes', group: 'data',
    title: {en: 'Schema indexes', zh: 'Schema 索引'},
    description: {en: 'Declare ordered composite and partial PostgreSQL indexes.', zh: '声明有序复合索引与 PostgreSQL 部分索引。'},
  },
  {
    source: 'docs/seeding.md', slug: 'data/seeding', group: 'data',
    title: {en: 'Seed data', zh: 'Seed 数据'},
    description: {en: 'Create reviewable and idempotent seed rows from the App Spec.', zh: '从 App Spec 创建可审查、幂等的 Seed 数据。'},
  },
  {
    source: 'docs/data-querying.md', slug: 'data/querying', group: 'data',
    title: {en: 'Resource queries', zh: '资源查询'},
    description: {en: 'Page through exact totals, filter related records and project readable fields.', zh: '获取精确总数，筛选关联记录，按权限选择返回字段。'},
  },
  {
    source: 'docs/aggregates.md', slug: 'data/aggregates', group: 'data',
    title: {en: 'Aggregates and trends', zh: '聚合与趋势'},
    description: {en: 'Group data by field or time period and declare resource charts.', zh: '按字段或时间段汇总数据，声明资源图表。'},
  },
  {
    source: 'docs/relation-display.md', slug: 'data/relation-display', group: 'data',
    title: {en: 'Relation display', zh: '关系展示'},
    description: {en: 'Render relation labels and lookup controls in generated applications.', zh: '在生成应用中渲染关系标签与查找控件。'},
  },
  {
    source: 'docs/saved-views.md', slug: 'data/saved-views', group: 'data',
    title: {en: 'Saved views', zh: '保存视图'},
    description: {en: 'Persist private list views and share query-state URLs.', zh: '保存私有列表视图并分享查询状态 URL。'},
  },
  {
    source: 'docs/soft-delete.md', slug: 'data/soft-delete', group: 'data',
    title: {en: 'Soft delete and history', zh: '软删除与历史'},
    description: {en: 'Archive, restore, and audit records without losing revision semantics.', zh: '在保留修订语义的前提下归档、恢复并审计记录。'},
  },
  {
    source: 'docs/aggregate-line-items-rfc.md', slug: 'data/aggregate-line-items', group: 'data',
    title: {en: 'Aggregate line items', zh: '聚合明细行'},
    description: {en: 'Model bounded aggregate children and transactional parent updates.', zh: '建模受限聚合子项与事务化父记录更新。'},
  },

  {
    source: 'docs/workflows.md', slug: 'application/workflows', group: 'application',
    title: {en: 'Entity workflows', zh: '实体工作流'},
    description: {en: 'Declare guarded state transitions and workflow actions.', zh: '声明带守卫条件的状态转换与工作流操作。'},
  },
  {
    source: 'docs/form-validation.md', slug: 'application/form-validation', group: 'application',
    title: {en: 'Form validation', zh: '表单校验'},
    description: {en: 'Typed conditional required and same-record comparisons.', zh: '类型化条件必填与同记录字段比较。'},
  },
  {
    source: 'docs/business-ui-semantics.md', slug: 'application/ui-semantics', group: 'application',
    title: {en: 'Business UI semantics', zh: '业务 UI 语义'},
    description: {en: 'Compile business intent into dense, consistent management interfaces.', zh: '将业务意图编译为紧凑一致的管理界面。'},
  },
  {
    source: 'docs/web-customization.md', slug: 'application/branding', group: 'application',
    title: {en: 'Branding and theme', zh: '品牌与主题'},
    description: {en: 'Configure user-owned branding, theme and common messages.', zh: '配置用户拥有的品牌、主题与常用文案。'},
  },
  {
    source: 'docs/headless-controller.md', slug: 'application/headless-controller', group: 'application',
    title: {en: 'Headless controllers', zh: '无头控制器'},
    description: {en: 'Keep generated resource behavior independent from visual components.', zh: '让生成资源行为独立于具体视觉组件。'},
  },
  {
    source: 'docs/bulk-operations.md', slug: 'application/bulk-operations', group: 'application',
    title: {en: 'Bulk operations', zh: '批量操作'},
    description: {en: 'Bulk update, delete, import, and export with partial-failure reporting.', zh: '支持带部分失败明细的批量更新、删除、导入与导出。'},
  },
  {
    source: 'docs/reports.md', slug: 'application/reports', group: 'application',
    title: {en: 'Reports', zh: '报表'},
    description: {en: 'Define report inputs, datasets, renderers, and access policies.', zh: '定义报表输入、数据集、渲染器与访问策略。'},
  },
  {
    source: 'docs/activity.md', slug: 'application/activity', group: 'application',
    title: {en: 'Record activity', zh: '记录动态'},
    description: {en: 'Expose authorized audit history alongside business records.', zh: '在业务记录旁展示经过授权的审计历史。'},
  },
  {
    source: 'docs/business-extensions.md', slug: 'application/extensions', group: 'application',
    title: {en: 'Business extensions', zh: '业务扩展与排错'},
    description: {en: 'Choose extensions and verify transaction and debugging behavior.', zh: '选择扩展入口，验证事务及排错行为。'},
  },
  {
    source: 'examples/business-extension-demo/README.md', slug: 'application/extension-example', group: 'application',
    title: {en: 'Extension journey example', zh: '业务扩展旅程示例'},
    description: {en: 'Run Policy and Hook failure cases with PostgreSQL.', zh: '在 PostgreSQL 上运行 Policy 与 Hook 失败场景。'},
  },

  {
    source: 'docs/email-verification.md', slug: 'platform/email-verification', group: 'platform',
    title: {en: 'Email verification', zh: '邮箱验证'},
    description: {en: 'Verify addresses with expiring, single-use tokens and captured mail.', zh: '使用限时一次性 Token 与邮件捕获完成邮箱验证。'},
  },
  {
    source: 'docs/organization-invitations.md', slug: 'platform/invitations', group: 'platform',
    title: {en: 'Organization invitations', zh: '组织邀请'},
    description: {en: 'Invite members into tenant-scoped organizations safely.', zh: '安全邀请成员加入租户隔离的组织。'},
  },
  {
    source: 'docs/oauth-oidc.md', slug: 'platform/oauth-oidc', group: 'platform',
    title: {en: 'OAuth and OIDC', zh: 'OAuth 与 OIDC'},
    description: {en: 'Connect external identities while preserving AppStruct sessions.', zh: '接入外部身份并保持 AppStruct 会话模型。'},
  },
  {
    source: 'docs/personal-api-tokens.md', slug: 'platform/api-tokens', group: 'platform',
    title: {en: 'Personal API tokens', zh: '个人 API Token'},
    description: {en: 'Create scoped, revocable credentials for API and automation access.', zh: '创建可限定范围、可撤销的 API 与自动化凭据。'},
  },
  {
    source: 'docs/billing.md', slug: 'platform/billing', group: 'platform',
    title: {en: 'Billing', zh: '收费'},
    description: {en: 'Configure Stripe checkout, subscriptions, webhooks, and reconciliation.', zh: '配置 Stripe Checkout、订阅、Webhook 与对账。'},
  },
  {
    source: 'docs/realtime.md', slug: 'platform/realtime', group: 'platform',
    title: {en: 'Realtime and presence', zh: '实时事件与在线状态'},
    description: {en: 'Deliver policy-filtered events, presence, and optional edit leases.', zh: '交付经 Policy 裁剪的事件、在线状态与可选编辑租约。'},
  },
  {
    source: 'docs/schedules.md', slug: 'platform/schedules', group: 'platform',
    title: {en: 'Schedules', zh: '定时任务'},
    description: {en: 'Run interval schedules with explicit missed-run semantics.', zh: '使用明确的漏跑语义执行固定间隔任务。'},
  },
  {
    source: 'docs/webhooks.md', slug: 'platform/webhooks', group: 'platform',
    title: {en: 'Signed webhooks', zh: '签名 Webhook'},
    description: {en: 'Deliver signed events through a durable, retryable outbox.', zh: '通过持久、可重试的 Outbox 交付签名事件。'},
  },
  {
    source: 'docs/saas-product-journey.md', slug: 'platform/saas-journey', group: 'platform',
    title: {en: 'SaaS walkthrough', zh: 'SaaS 示例流程'},
    description: {en: 'Follow a file from upload through report generation and billing.', zh: '从文件上传到报表生成和计费。'},
  },
  {
    source: 'docs/saas-product-capabilities.md', slug: 'platform/saas-capabilities', group: 'platform',
    title: {en: 'SaaS reference', zh: 'SaaS 功能参考'},
    description: {en: 'Inspect account, team, credit and collaboration contracts in the demo.', zh: '查阅示例中的账号、团队、点数和协作接口。'},
  },

  {
    source: 'docs/deployment.md', slug: 'delivery/deployment', group: 'delivery',
    title: {en: 'Deployment', zh: '部署'},
    description: {en: 'Build immutable artifacts and run migrations as an explicit release step.', zh: '构建不可变产物，并将迁移作为显式发布步骤。'},
  },
  {
    source: 'docs/runtime-config.md', slug: 'delivery/runtime', group: 'delivery',
    title: {en: 'Runtime configuration', zh: '运行环境与网络'},
    description: {en: 'Configure secrets, network boundaries and graceful shutdown.', zh: '配置密钥、网络边界和优雅停机。'},
  },
  {
    source: 'docs/release-review.md', slug: 'delivery/review', group: 'delivery',
    title: {en: 'Release approvals', zh: '发布审查与审批'},
    description: {en: 'Review CI evidence and record migration and application approvals separately.', zh: '审查 CI 证据，分别审批并登记迁移和应用部署。'},
  },
  {
    source: 'docs/security-headers.md', slug: 'delivery/security-headers', group: 'delivery',
    title: {en: 'Security headers', zh: '安全响应头'},
    description: {en: 'Default response headers on every generated route, with spec-level overrides.', zh: '为所有生成路由提供默认响应头，并支持 Spec 级覆盖。'},
  },

  {
    source: 'docs/admin-console.md', slug: 'operations/admin-console', group: 'operations',
    title: {en: 'Administration console', zh: '运维控制台'},
    description: {en: 'Inspect health, queues, deliveries, and guarded recovery actions.', zh: '查看健康、队列、投递与受保护的恢复操作。'},
  },
  {
    source: 'docs/observability.md', slug: 'operations/observability', group: 'operations',
    title: {en: 'Metrics and workloads', zh: '指标与数据库负载'},
    description: {en: 'Measure API latency, database work, and bounded operational labels.', zh: '测量 API 延迟、数据库工作量与有界运维标签。'},
  },
  {
    source: 'docs/authentication-limits.md', slug: 'operations/authentication-limits', group: 'operations',
    title: {en: 'Authentication limits', zh: '认证与邮件限流'},
    description: {en: 'Understand shared database rate limits and deployment boundaries.', zh: '了解共享数据库限流和部署边界。'},
  },
  {
    source: 'docs/data-lifecycle.md', slug: 'operations/data-lifecycle', group: 'operations',
    title: {en: 'File and audit lifecycle', zh: '文件与审计生命周期'},
    description: {en: 'Manage file references, collection, audit redaction and retention.', zh: '管理文件引用回收与审计脱敏留存。'},
  },
  {
    source: 'docs/report-renderer.md', slug: 'operations/report-renderer', group: 'operations',
    title: {en: 'HTTP report renderer', zh: 'HTTP 报表渲染器'},
    description: {en: 'Render production PDF reports via an external HTTP renderer plugin.', zh: '通过外部 HTTP 渲染插件服务生成生产 PDF 报表。'},
  },
  {
    source: 'docs/product-journeys.md', slug: 'operations/product-journeys', group: 'operations',
    title: {en: 'Product journey records', zh: '产品旅程记录'},
    description: {en: 'Record opt-in local journey timings without commands or credentials.', zh: '自愿记录本地旅程耗时，不保存命令或凭证。'},
  },

  {
    source: 'PRODUCT.en.md', translation: 'PRODUCT.md', slug: 'project/product', group: 'project',
    title: {en: 'Product baseline', zh: '产品基线'},
    description: {en: 'The problem, product principles, target users, and capability scope.', zh: '产品问题、原则、目标用户与能力范围。'},
  },
  {
    source: 'TECHNICAL_DESIGN.en.md', translation: 'TECHNICAL_DESIGN.md', slug: 'project/technical-design', group: 'project',
    title: {en: 'Technical design', zh: '技术设计'},
    description: {en: 'Architecture, crate ownership, protocols, and delivery sequence.', zh: '架构、Crate 职责、核心协议与交付顺序。'},
  },
  {
    source: 'docs/compatibility.md', slug: 'start/contracts', group: 'project',
    title: {en: 'Current format contracts', zh: '当前格式契约'},
    description: {en: 'Review supported read and write behavior for the current format.', zh: '查看当前格式支持的读写规则。'},
  },
  {
    source: 'docs/roadmap.md', slug: 'project/product-roadmap', group: 'project',
    title: {en: 'Product roadmap', zh: '产品路线图'},
    description: {en: 'Proposed priorities, delivery order, and acceptance scenarios for user pilots.', zh: '下一阶段的产品优先级、建议交付顺序和用户试点验收目标。'},
  },
  {
    source: 'docs/next-product-roadmap.md', slug: 'project/roadmap', group: 'project',
    title: {en: 'Roadmap archive', zh: '路线图归档'},
    description: {en: 'Historical priorities and acceptance criteria for the technical preview.', zh: '技术预览阶段的产品计划与验收记录。'},
  },
  {
    source: 'docs/continuous-integration.md', slug: 'delivery/quality-gates', group: 'project',
    title: {en: 'Repository quality gates', zh: '仓库质量门禁'},
    description: {en: 'Run PR and release checks and inspect retained diagnostics.', zh: '执行 PR 与发布检查，并查看保留的诊断产物。'},
  },
  {
    source: 'docs/releasing.md', slug: 'delivery/releasing', group: 'project',
    title: {en: 'Releasing AppStruct', zh: '发布 AppStruct'},
    description: {en: 'Cut and verify framework releases with reproducible checks.', zh: '通过可复现检查完成框架版本发布。'},
  },
  {
    source: 'docs/release-0.2.0.md', slug: 'delivery/release-0.2.0', group: 'project',
    title: {en: '0.2.0 candidate', zh: '0.2.0 发布候选'},
    description: {en: 'Candidate scope, current contracts and remaining platform gates.', zh: '候选范围、当前契约与待执行的平台验收。'},
  },
  {
    source: 'docs/optimization-progress.md', slug: 'delivery/optimization', group: 'project',
    title: {en: 'Delivery optimization', zh: '交付优化'},
    description: {en: 'Track compiler, generator, and build-time improvements.', zh: '记录编译器、生成器与构建耗时优化。'},
  },
].map(page => ({
  ...page, translation: page.translation || page.source.replace(/\.md$/, '.zh-CN.md'),
}));
