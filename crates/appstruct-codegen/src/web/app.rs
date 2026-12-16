use appstruct_ir::AppIr;

pub(super) fn requires_registry(ir: &AppIr) -> bool {
    !ir.pages.is_empty()
        || ir
            .entities
            .iter()
            .flat_map(|entity| &entity.fields)
            .any(|field| field.ui_component.is_some())
}

#[allow(clippy::too_many_lines)]
pub(super) fn source(ir: &AppIr) -> String {
    let dashboard = ir.dashboard.is_some();
    if !ir.auth.enabled {
        return include_str!("../../templates/web/App.tsx")
            .replace(
                "__RESOURCE_HOOK__",
                if dashboard { "" } else { ", useVisibleResources" },
            )
            .replace(
                "__REACT_IMPORT__",
                if dashboard {
                    "import { useState } from \"react\";\nimport { lazyRouteComponent as lazy } from \"@tanstack/react-router\";"
                } else {
                    "import { useState } from \"react\";"
                },
            )
            .replace(
                "__DASHBOARD_PAGE__",
                if dashboard {
                    "const DashboardPage = lazy(() => import(\"../dashboard/DashboardPage\").then(({ DashboardPage: component }) => ({ default: component })));\n"
                } else {
                    ""
                },
            )
            .replace(
                "__DASHBOARD_ROUTE__",
                if dashboard {
                    "          { path: \"/dashboard\", component: DashboardPage },\n"
                } else {
                    ""
                },
            )
            .replace(
                "__HOME_REDIRECT__",
                if dashboard {
                    "  return <Navigate to=\"/dashboard\" replace />;"
                } else {
                    "  const first = useVisibleResources(resources)[0];\n  return (\n    <Navigate\n      to={`/${first?.slug ?? workspacePages[0]?.path ?? \"empty\"}`}\n      replace\n    />\n  );"
                },
            );
    }
    let audit = ir.audit.enabled;
    let audit_redirect = audit && !dashboard;
    let report = ir.report.enabled;
    let billing = ir.billing.enabled;
    let tenant = ir.tenant.enabled;
    include_str!("../../templates/web/AppAuthenticated.tsx")
        .replace(
            "__DASHBOARD_PAGE__",
            if dashboard {
                "const DashboardPage = lazy(() => import(\"../dashboard/DashboardPage\").then(({ DashboardPage: component }) => ({ default: component })));\n"
            } else {
                ""
            },
        )
        .replace(
            "__DASHBOARD_ROUTE__",
            if dashboard {
                "    { path: \"/dashboard\", component: DashboardPage },\n"
            } else {
                ""
            },
        )
        .replace("__FILE_PAGE__", if ir.file.enabled { "const FilesPage = lazy(() => import(\"../file/FilesPage\").then(({ FilesPage: component }) => ({ default: component })));" } else { "" })
        .replace("__FILE_ROUTE__", if ir.file.enabled { "    { path: \"/files\", component: FilesPage }," } else { "" })
        .replace("__PRODUCT_PAGES__", &format!("{}\n{}", if ir.tenant.enabled { "const TeamPage = lazy(() => import(\"../product/ProductPages\").then(({ TeamPage: component }) => ({ default: component })));\nconst CreditsPage = lazy(() => import(\"../product/ProductPages\").then(({ CreditsPage: component }) => ({ default: component })));" } else { "" }, "const TaskCenterPage = lazy(() => import(\"../product/TaskCenterPage\").then(({ TaskCenterPage: component }) => ({ default: component })));"))
        .replace("__PRODUCT_ROUTES__", &format!("{}\n{}", if ir.tenant.enabled { "{ path: \"/team\", component: TeamPage },\n{ path: \"/credits\", component: CreditsPage }," } else { "" }, "{ path: \"/results\", component: TaskCenterPage },"))
        .replace(
            "__REACT_IMPORT__",
            "import { useState } from \"react\";\nimport { lazyRouteComponent as lazy } from \"@tanstack/react-router\";",
        )
        .replace(
            "__RESOURCE_IMPORT__",
            if audit_redirect {
                "import { auditAccess, resources } from \"../generated/resources\";"
            } else {
                "import { resources } from \"../generated/resources\";"
            },
        )
        .replace(
            "__RESOURCE_ACCESS_IMPORT__",
            if dashboard {
                ""
            } else if audit_redirect {
                "import { useCanAccessRule, useVisibleResources } from \"../resource\";"
            } else {
                "import { useVisibleResources } from \"../resource\";"
            },
        )
        .replace(
            "__TENANT_IMPORT__",
            if tenant {
                "import { InvitationAcceptPage, OnboardingPage, OrganizationPage, RequireTenant, TenantProvider } from \"../tenant/Tenant\";"
            } else {
                ""
            },
        )
        .replace(
            "__AUDIT_PAGE__",
            if audit {
                "const AuditPage = lazy(() => import(\"../audit/AuditPage\").then(({ AuditPage: component }) => ({ default: component })));\n"
            } else {
                ""
            },
        )
        .replace(
            "__REPORT_PAGE__",
            if report {
                "const ReportPage = lazy(() => import(\"../report/ReportPage\").then(({ ReportPage: component }) => ({ default: component })));\n"
            } else {
                ""
            },
        )
        .replace(
            "__BILLING_PAGE__",
            if billing {
                "const BillingPage = lazy(() => import(\"../billing/BillingPage\").then(({ BillingPage: component }) => ({ default: component })));\n"
            } else { "" },
        )
        .replace(
            "__BILLING_ADMIN_PAGE__",
            if billing {
                "const AdminBillingPage = lazy(() => import(\"../billing/AdminBillingPage\").then(({ AdminBillingPage: component }) => ({ default: component })));\n"
            } else {
                ""
            },
        )
        .replace(
            "__TENANT_ROOT__",
            if tenant {
                "function TenantRoot() {\n  return <TenantProvider><Outlet /></TenantProvider>;\n}\n"
            } else {
                ""
            },
        )
        .replace(
            "__INVITATION_ROUTE__",
            if tenant {
                "    { path: \"/accept-invitation\", component: InvitationAcceptPage },"
            } else {
                ""
            },
        )
        .replace(
            "__AUTHENTICATED_SCOPE__",
            if tenant {
                "{ id: \"_tenant\", component: TenantRoot, children: [account, { id: \"_workspace\", component: RequireTenant, children: [layout] }] }"
            } else {
                "{ id: \"_session\", component: Outlet, children: [account, layout] }"
            },
        )
        .replace("__ONBOARDING_ROUTE__", if tenant { "      { path: \"/onboarding\", component: OnboardingPage }," } else { "" })
        .replace(
            "__AUDIT_ROUTE__",
            if audit {
                "    { path: \"/audit\", component: AuditPage },"
            } else {
                ""
            },
        )
        .replace(
            "__REPORT_ROUTE__",
            if report {
                "    { path: \"/reports\", component: ReportPage },"
            } else {
                ""
            },
        )
        .replace(
            "__BILLING_ROUTE__",
            if billing { "    { path: \"/billing\", component: BillingPage }," } else { "" },
        )
        .replace(
            "__BILLING_ADMIN_ROUTE__",
            if billing {
                "    { path: \"/admin/billing\", component: AdminBillingPage },"
            } else {
                ""
            },
        )
        .replace(
            "__ORGANIZATION_ROUTE__",
            if tenant {
                "    { path: \"/organization\", component: OrganizationPage },"
            } else {
                ""
            },
        )
        .replace(
            "__HOME_REDIRECT__",
            if dashboard {
                "  return <Navigate to=\"/dashboard\" replace />;"
            } else if audit {
                "  const first = useVisibleResources(resources)[0];\n  const canReadAudit = useCanAccessRule(auditAccess);\n  return <Navigate to={`/${first?.slug ?? workspacePages[0]?.path ?? (canReadAudit ? \"audit\" : \"empty\")}`} replace />;"
            } else {
                "  const first = useVisibleResources(resources)[0];\n  return <Navigate to={`/${first?.slug ?? workspacePages[0]?.path ?? \"empty\"}`} replace />;"
            },
        )
}

pub(super) fn layout_source(ir: &AppIr) -> String {
    let title = super::app_display_name(&ir.app.name);
    let dashboard = ir.dashboard.is_some();
    if !ir.auth.enabled {
        return include_str!("../../templates/web/Layout.tsx")
            .replace("__APP_TITLE__", &title)
            .replace(
                "__DASHBOARD_LINK__",
                if dashboard {
                    "          <NavLink to=\"/dashboard\">\n            <LayoutDashboard size={17} aria-hidden />\n            <span>{t(\"Dashboard\")}</span>\n          </NavLink>\n"
                } else {
                    ""
                },
            );
    }
    let audit = ir.audit.enabled;
    let report = ir.report.enabled;
    let billing = ir.billing.enabled;
    let tenant = ir.tenant.enabled;
    include_str!("../../templates/web/LayoutAuthenticated.tsx")
        .replace("__HISTORY_ICON__", if audit { ", History" } else { "" })
        .replace("__REPORT_ICON__", ", FileText")
        .replace("__BILLING_ICON__", if billing { ", CreditCard" } else { "" })
        .replace(
            "__AUDIT_RESOURCE_IMPORT__",
            if audit {
                "import { auditAccess } from \"../generated/resources\";"
            } else {
                ""
            },
        )
        .replace(
            "__RESOURCE_HOOKS__",
            if audit {
                "useCanAccessRule, useVisibleResources"
            } else {
                "useVisibleResources"
            },
        )
        .replace(
            "__TENANT_IMPORT__",
            if tenant {
                "import { TenantSwitcher } from \"../tenant/Tenant\";"
            } else {
                ""
            },
        )
        .replace(
            "__AUDIT_ACCESS__",
            if audit {
                "  const canReadAudit = useCanAccessRule(auditAccess);"
            } else {
                ""
            },
        )
        .replace(
            "__TENANT_SWITCHER__",
            if tenant {
                "      <TenantSwitcher />"
            } else {
                ""
            },
        )
        .replace(
            "__AUDIT_LINK__",
            if audit {
                "        {canReadAudit && <NavLink to=\"/audit\"><History size={15} /> {uiText(\"auditLog\")}</NavLink>}"
            } else {
                ""
            },
        )
        .replace(
            "__REPORT_LINK__",
            if report {
                "        <NavLink to=\"/reports\"><FileText size={15} /> {uiText(\"reports\")}</NavLink><NavLink to=\"/results\"><FileText size={15} /> {t(\"Tasks and results\")}</NavLink>"
            } else {
                "        <NavLink to=\"/results\"><FileText size={15} /> {t(\"Tasks and results\")}</NavLink>"
            },
        )
        .replace(
            "__BILLING_LINK__",
            if billing { "        <NavLink to=\"/billing\"><CreditCard size={15} /> {uiText(\"billing\")}</NavLink>" } else { "" },
        )
        .replace("__APP_TITLE__", &title)
        .replace(
            "__DASHBOARD_LINK__",
            if dashboard {
                "            <NavLink to=\"/dashboard\"><LayoutDashboard size={17} aria-hidden /><span>{t(\"Dashboard\")}</span></NavLink>\n"
            } else {
                ""
            },
        )
        .replace("__FILE_LINK__", if ir.file.enabled { "<NavLink to=\"/files\"><FileIcon size={15} /> {uiText(\"files\")}</NavLink>" } else { "" })
        .replace("__FILE_ICON__", if ir.file.enabled { ", File as FileIcon" } else { "" })
}
