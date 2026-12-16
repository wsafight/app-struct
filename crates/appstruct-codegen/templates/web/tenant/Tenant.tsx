import { AppBrand, formatDate } from "../ui";
import { t } from "../ui";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Building2, MailPlus, Plus, Trash2, Users } from "lucide-react";
import {
  type FormEvent,
  type ReactNode,
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { Link, Navigate, Outlet, useSearchParams } from "../navigation";
import { workspacePath } from "../generated/registry";
import { PromptDialog } from "../components/Dialog";
import {
  tenantApi,
  tenantStorageKey,
  type TenantInvitation,
  type TenantOrganization,
} from "../generated/client";
import {
  appQueryKeys,
  bumpTenantContextVersion,
  clearTenantDraftStorage,
  getTenantContextVersion,
  setTenantScope,
} from "../query";
import { errorMessage } from "../resource";

const TENANT_BROADCAST_CHANNEL = "appstruct:tenant";

interface TenantBroadcastMessage {
  type: "tenant-changed";
  tenantId: string;
}

interface TenantContextValue {
  loading: boolean;
  organizations: TenantOrganization[];
  current: TenantOrganization | null;
  contextVersion: number;
  create(name: string): Promise<void>;
  select(id: string): void;
}

const TenantContext = createContext<TenantContextValue | null>(null);
const EMPTY_ORGANIZATIONS: TenantOrganization[] = [];

function isTenantScopedQuery(query: { queryKey: readonly unknown[] }): boolean {
  const root = query.queryKey[0];
  return root !== appQueryKeys.session[0] && root !== "tenant";
}

function broadcastTenantChange(tenantId: string): void {
  if (typeof BroadcastChannel === "undefined") return;
  try {
    const channel = new BroadcastChannel(TENANT_BROADCAST_CHANNEL);
    channel.postMessage({
      type: "tenant-changed",
      tenantId,
    } satisfies TenantBroadcastMessage);
    channel.close();
  } catch {
    // BroadcastChannel can be unavailable in restricted contexts.
  }
}

export function TenantProvider({ children }: { children: ReactNode }) {
  const queryClient = useQueryClient();
  const [selectedId, setSelectedId] = useState(() => {
    const initial = tenantApi.current() ?? "";
    setTenantScope(initial || null);
    return initial;
  });
  const [contextVersion, setContextVersion] = useState(() =>
    getTenantContextVersion(),
  );
  const organizationsQuery = useQuery({
    queryKey: appQueryKeys.tenant.organizations,
    queryFn: ({ signal }) => tenantApi.listOrganizations({ signal }),
  });
  const organizations = organizationsQuery.data?.data ?? EMPTY_ORGANIZATIONS;
  const current =
    organizations.find((item) => item.id === selectedId) ??
    organizations[0] ??
    null;

  const clearTenantQueries = useCallback(
    (nextTenantId?: string, broadcast = false) => {
      if (nextTenantId !== undefined) {
        setTenantScope(nextTenantId || null);
      }
      const nextVersion = bumpTenantContextVersion();
      setContextVersion(nextVersion);
      clearTenantDraftStorage();
      void queryClient.cancelQueries({ predicate: isTenantScopedQuery });
      void queryClient.resetQueries({ predicate: isTenantScopedQuery });
      if (broadcast && nextTenantId !== undefined) {
        broadcastTenantChange(nextTenantId);
      }
    },
    [queryClient],
  );

  const createOrganization = useMutation({
    mutationFn: tenantApi.createOrganization,
    onSuccess: (organization) => {
      tenantApi.select(organization.id);
      setSelectedId(organization.id);
      queryClient.setQueryData(
        appQueryKeys.tenant.organizations,
        (previous: { data: TenantOrganization[] } | undefined) => ({
          data: [...(previous?.data ?? []), organization].sort((a, b) =>
            a.name.localeCompare(b.name),
          ),
        }),
      );
      clearTenantQueries(organization.id, true);
    },
  });

  useEffect(() => {
    if (organizationsQuery.isSuccess) {
      if (current) {
        tenantApi.select(current.id);
        setTenantScope(current.id);
        if (current.id !== selectedId) setSelectedId(current.id);
      } else {
        tenantApi.clear();
        setTenantScope(null);
        if (selectedId) setSelectedId("");
      }
    }
    const syncRemoteTenant = (nextTenantId: string) => {
      setSelectedId(nextTenantId);
      clearTenantQueries(nextTenantId, false);
      void queryClient.invalidateQueries({
        queryKey: appQueryKeys.tenant.organizations,
      });
    };
    const handleStorage = (event: StorageEvent) => {
      if (event.key !== tenantStorageKey) return;
      syncRemoteTenant(tenantApi.current() ?? "");
    };
    window.addEventListener("storage", handleStorage);
    let channel: BroadcastChannel | null = null;
    if (typeof BroadcastChannel !== "undefined") {
      try {
        channel = new BroadcastChannel(TENANT_BROADCAST_CHANNEL);
        channel.onmessage = (event: MessageEvent<TenantBroadcastMessage>) => {
          if (event.data?.type !== "tenant-changed") return;
          const nextTenantId = event.data.tenantId ?? "";
          if (nextTenantId) tenantApi.select(nextTenantId);
          else tenantApi.clear();
          syncRemoteTenant(nextTenantId);
        };
      } catch {
        channel = null;
      }
    }
    return () => {
      window.removeEventListener("storage", handleStorage);
      channel?.close();
    };
  }, [
    clearTenantQueries,
    current,
    organizationsQuery.isSuccess,
    queryClient,
    selectedId,
  ]);

  const value = useMemo<TenantContextValue>(
    () => ({
      loading: organizationsQuery.isPending,
      organizations,
      current,
      contextVersion,
      async create(name) {
        await createOrganization.mutateAsync(name);
      },
      select(id) {
        if (id === current?.id) return;
        tenantApi.select(id);
        setSelectedId(id);
        clearTenantQueries(id, true);
      },
    }),
    [
      clearTenantQueries,
      contextVersion,
      createOrganization,
      current,
      organizations,
      organizationsQuery.isPending,
    ],
  );

  return (
    <TenantContext.Provider value={value}>{children}</TenantContext.Provider>
  );
}

export function useTenant(): TenantContextValue {
  const value = useContext(TenantContext);
  if (!value) throw new Error("TenantProvider is missing");
  return value;
}

export function RequireTenant() {
  const tenant = useTenant();
  if (tenant.loading)
    return <div className="auth-loading" aria-label={t("Loading")} />;
  return tenant.current ? (
    <Outlet key={tenant.current.id} />
  ) : (
    <TenantOnboarding />
  );
}

export function TenantSwitcher() {
  const tenant = useTenant();
  const [creating, setCreating] = useState(false);
  return (
    <>
      <div className="tenant-switcher">
        <Building2 size={16} aria-hidden />
        <select
          aria-label={t("Current organization")}
          title={tenant.current?.name}
          value={tenant.current?.id ?? ""}
          onChange={(event) => tenant.select(event.target.value)}
        >
          {tenant.organizations.map((organization) => (
            <option key={organization.id} value={organization.id}>
              {organization.name}
            </option>
          ))}
        </select>
        <Link
          to="/organization"
          title={t("Organization settings")}
          aria-label={t("Organization settings")}
        >
          <Users size={15} />
        </Link>
        <button
          type="button"
          title={t("Create organization")}
          aria-label={t("Create organization")}
          onClick={() => setCreating(true)}
        >
          <Plus size={15} />
        </button>
      </div>
      <PromptDialog
        open={creating}
        title={t("Create organization")}
        label={t("Organization name")}
        confirmLabel="Create"
        onCancel={() => setCreating(false)}
        onConfirm={async (name) => {
          await tenant.create(name);
          setCreating(false);
        }}
      />
    </>
  );
}

export function OrganizationPage() {
  const tenant = useTenant();
  const queryClient = useQueryClient();
  const [email, setEmail] = useState("");
  const owner = tenant.current?.role === "owner";
  const queryKey = appQueryKeys.tenant.invitations(tenant.current?.id ?? "");
  const invitationsQuery = useQuery({
    queryKey,
    queryFn: ({ signal }) => tenantApi.listInvitations({ signal }),
    enabled: owner,
  });
  const invitations = invitationsQuery.data?.data ?? [];
  const inviteMutation = useMutation({
    mutationFn: (invitationEmail: string) => tenantApi.invite(invitationEmail),
    onSuccess: (invitation) => {
      queryClient.setQueryData(
        queryKey,
        (previous: { data: TenantInvitation[] } | undefined) => ({
          data: [invitation, ...(previous?.data ?? [])],
        }),
      );
      setEmail("");
    },
  });
  const revokeMutation = useMutation({
    mutationFn: tenantApi.revokeInvitation,
    onSuccess: (_, id) => {
      queryClient.setQueryData(
        queryKey,
        (previous: { data: TenantInvitation[] } | undefined) => ({
          data: (previous?.data ?? []).filter((item) => item.id !== id),
        }),
      );
    },
  });
  const requestError =
    inviteMutation.error ?? revokeMutation.error ?? invitationsQuery.error;
  const error = requestError ? errorMessage(requestError) : "";

  async function invite(event: FormEvent) {
    event.preventDefault();
    try {
      await inviteMutation.mutateAsync(email);
    } catch {
      // The mutation state renders the request error.
    }
  }

  return (
    <main className="page">
      <div className="page-heading">
        <div>
          <h1> {t("Organization")}</h1>
          <p>
            {t("Manage members and invitations for")}
            {tenant.current?.name}.
          </p>
        </div>
      </div>
      {error && (
        <div className="alert" role="alert">
          {error}
        </div>
      )}
      {owner ? (
        <>
          <section className="form-frame invitation-form">
            <h2>{t("Invite a member")}</h2>
            <form className="toolbar" onSubmit={(event) => void invite(event)}>
              <label className="sr-only" htmlFor="invitation-email">
                {t("Email")}
              </label>
              <input
                id="invitation-email"
                type="email"
                value={email}
                onChange={(event) => setEmail(event.target.value)}
                placeholder="name@example.com"
                required
              />
              <button
                className="primary-button"
                disabled={inviteMutation.isPending}
              >
                <MailPlus size={16} /> {t("Invite")}
              </button>
            </form>
          </section>
          <section className="table-frame invitation-list">
            <table>
              <thead>
                <tr>
                  <th>{t("Email")}</th>
                  <th> {t("Role")}</th>
                  <th> {t("Status")} </th>
                  <th> {t("Expires")}</th>
                  <th aria-label={t("Actions")} />
                </tr>
              </thead>
              <tbody>
                {invitations.map((invitation) => (
                  <tr key={invitation.id}>
                    <td>{invitation.email}</td>
                    <td>{invitation.role}</td>
                    <td>
                      {invitation.accepted_at ? t("Accepted") : t("Pending")}
                    </td>
                    <td>{formatDate(invitation.expires_at)}</td>
                    <td>
                      {!invitation.accepted_at && (
                        <button
                          type="button"
                          className="icon-button danger"
                          title={t("Revoke invitation")}
                          aria-label={t("Revoke invitation for {0}", {
                            "0": invitation.email,
                          })}
                          disabled={revokeMutation.isPending}
                          onClick={() => revokeMutation.mutate(invitation.id)}
                        >
                          <Trash2 size={15} />
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {invitations.length === 0 && (
              <div className="empty"> {t("No invitations yet")}</div>
            )}
          </section>
        </>
      ) : (
        <div className="alert" role="status">
          {t("Only organization owners can manage invitations.")}
        </div>
      )}
    </main>
  );
}

export function InvitationAcceptPage() {
  const [params] = useSearchParams();
  const [status, setStatus] = useState<"loading" | "accepted" | "error">(
    "loading",
  );
  const [message, setMessage] = useState("");
  const requestedToken = useRef<string | null>(null);
  const token = params.get("token");
  useEffect(() => {
    if (!token) {
      setStatus("error");
      setMessage(t("This invitation link is missing its token."));
      return;
    }
    if (requestedToken.current === token) return;
    requestedToken.current = token;
    let active = true;
    tenantApi
      .acceptInvitation(token)
      .then((organization) => {
        if (!active) return;
        tenantApi.select(organization.id);
        setStatus("accepted");
        setMessage(t("You joined {0}.", { "0": organization.name }));
        window.history.replaceState({}, "", "/organization");
      })
      .catch((reason) => {
        if (active) {
          setStatus("error");
          setMessage(errorMessage(reason));
        }
      });
    return () => {
      active = false;
    };
  }, [token]);
  return (
    <main className="auth-page">
      <div className="auth-panel">
        <div className="auth-brand"><AppBrand fallbackTitle="__APP_TITLE__" /></div>
        <h1>
          {status === "loading"
            ? t("Accepting invitation")
            : status === "accepted"
              ? t("Invitation accepted")
              : t("Invitation unavailable")}
        </h1>
        {status === "loading" ? (
          <div className="auth-loading" aria-label={t("Loading")} />
        ) : status === "accepted" ? (
          <>
            <p>{message}</p>
            <Link className="primary-button" to="/organization">
              {t("Open organization")}
            </Link>
          </>
        ) : (
          <div className="alert" role="alert">
            {message}
          </div>
        )}
      </div>
    </main>
  );
}

export function OnboardingPage() {
  const tenant = useTenant();
  if (tenant.loading)
    return <div className="auth-loading" aria-label={t("Loading")} />;
  return tenant.current ? (
    <Navigate to={workspacePath} replace />
  ) : (
    <TenantOnboarding />
  );
}

function TenantOnboarding() {
  const tenant = useTenant();
  const [name, setName] = useState("");
  const [error, setError] = useState("");
  async function submit(event: FormEvent) {
    event.preventDefault();
    setError("");
    try {
      await tenant.create(name);
    } catch (reason) {
      setError(errorMessage(reason));
    }
  }
  return (
    <main className="auth-page">
      <div className="auth-panel">
        <div className="auth-brand"><AppBrand fallbackTitle="__APP_TITLE__" /></div>
        <h1>{t("Create organization")}</h1>
        {error && (
          <div className="alert" role="alert">
            {error}
          </div>
        )}
        <form className="auth-form" onSubmit={(event) => void submit(event)}>
          <label>
            {t("Name")}
            <input
              value={name}
              maxLength={120}
              onChange={(event) => setName(event.target.value)}
              required
            />
          </label>
          <button className="primary-button">
            <Building2 size={17} /> {t("Create")}
          </button>
        </form>
      </div>
    </main>
  );
}
