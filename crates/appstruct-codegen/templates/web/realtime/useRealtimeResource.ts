import { useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { subscribeRealtime } from "../generated/client";
import { currentTenantScope, resourceQueryKeys } from "../query";
import { useResourceActor, type ResourceDefinition } from "../resource";

export function useRealtimeResource(resources: ResourceDefinition[]): void {
  const queryClient = useQueryClient();
  const tenantScope = currentTenantScope();
  const actor = useResourceActor();
  const identity = JSON.stringify([actor?.id, actor?.roles]);
  const scopes = JSON.stringify([...new Set(resources)].map((resource) => ({
    id: resource.id,
    slug: resource.slug,
    prefix: resource.eventPrefix,
    transitions: resource.workflow?.transitions.map((item) => item.name) ?? [],
  })));

  useEffect(() => {
    const subscriptions: { id: string; slug: string; prefix: string; transitions: string[] }[] = JSON.parse(scopes);
    const cleanup = subscriptions.map(({id, slug, prefix, transitions}) => {
      const source = subscribeRealtime({ resource: slug });
      const queryKey = resourceQueryKeys.all(id);
      let timer: ReturnType<typeof setTimeout> | undefined;
      const refresh = () => {
        timer ??= setTimeout(() => {
          timer = undefined;
          void queryClient.invalidateQueries({queryKey});
        }, 50);
      };
      for (const event of [
        `${prefix}.created`, `${prefix}.updated`, `${prefix}.deleted`,
        ...transitions.map((name) => `${prefix}.workflow.${name}`),
        "open", "resync",
      ]) source.addEventListener(event, refresh);
      return () => {
        source.close();
        clearTimeout(timer);
      };
    });
    return () => cleanup.forEach((close) => close());
  }, [scopes, identity, tenantScope, queryClient]);
}
