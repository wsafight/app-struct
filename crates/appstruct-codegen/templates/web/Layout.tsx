import { AppBrand, t, uiText } from "../ui";
import { ChevronRight, LayoutDashboard, Menu, Table2, X } from "lucide-react";
import { useRef, useState } from "react";
import { AppearanceSettings } from "../components/AppearanceSettings";
import { NavLink, Outlet, useLocation } from "../navigation";
import { type ResourceDefinition, useVisibleResources } from "../resource";
import { GlobalSearch } from "../components/GlobalSearch";

export function Layout({
  resources,
  pages,
}: {
  resources: ResourceDefinition[];
  pages: readonly { name: string; label: string; path: string }[];
}) {
  const visibleResources = useVisibleResources(resources);
  const { pathname } = useLocation();
  const [openPath, setOpenPath] = useState<string | null>(null);
  const menuOpen = openPath === pathname;
  const toggle = useRef<HTMLButtonElement>(null);
  const section =
    pathname === "/dashboard"
      ? t("Dashboard")
      : visibleResources.find(
          (resource) => pathname.split("/")[1] === resource.slug,
        )?.label ??
        pages.find((page) => pathname === `/${page.path}`)?.label ??
        uiText("workspace");
  return (
    <div className="shell">
      <aside className="sidebar" onKeyDown={(event) => {
        if (event.key === "Escape" && menuOpen) {
          setOpenPath(null);
          toggle.current?.focus();
        }
      }}>
        <div className="sidebar-brand-row">
          <div className="brand">
            <AppBrand fallbackTitle="__APP_TITLE__" />
          </div>
          <button type="button" ref={toggle} className="icon-button mobile-nav-toggle" aria-label={t("Toggle navigation")} aria-expanded={menuOpen} aria-controls="workspace-navigation" onClick={() => setOpenPath(menuOpen ? null : pathname)}>
            {menuOpen ? <X size={20} /> : <Menu size={20} />}
          </button>
        </div>
        <nav id="workspace-navigation" className="workspace-navigation" data-open={menuOpen} aria-label={uiText("resources")} onClick={(event) => {
          if (event.target instanceof Element && event.target.closest("a")) setOpenPath(null);
        }}>
          <span className="nav-heading">{uiText("workspace")}</span>
__DASHBOARD_LINK__          {visibleResources.map((resource) => (
            <NavLink key={resource.name} to={`/${resource.slug}`}>
              <Table2 size={17} aria-hidden />
              <span>{resource.label}</span>
            </NavLink>
          ))}
          {pages.map((page) => (
            <NavLink key={page.name} to={`/${page.path}`}>
              <LayoutDashboard size={17} aria-hidden />
              <span>{page.label}</span>
            </NavLink>
          ))}
        </nav>
      </aside>
      <div className="workspace">
        <header className="topbar">
          <div className="workspace-breadcrumb">
            <span>{uiText("workspace")}</span>
            <ChevronRight size={14} aria-hidden />
            <strong>{section}</strong>
          </div>
          <GlobalSearch resources={visibleResources} />
          <AppearanceSettings />
        </header>
        <Outlet />
      </div>
    </div>
  );
}
