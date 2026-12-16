import {
  lazyRouteComponent,
  type AsyncRouteComponent,
} from "@tanstack/react-router";
import { resources } from "../generated/resources";
import type { AppStructRegistry } from "../generated/registry";
import { validateResourceSearch, type RuntimeRoute } from "../navigation";

const ResourceDetail = lazyRouteComponent(
  () => import("../pages/ResourceDetail"),
  "ResourceDetail",
);
const ResourceForm = lazyRouteComponent(
  () => import("../pages/ResourceForm"),
  "ResourceForm",
);
const ResourceList = lazyRouteComponent(
  () => import("../pages/ResourceList"),
  "ResourceList",
);

function resourcePage<Props extends object>(
  Page: AsyncRouteComponent<Props>,
  props: Props,
) {
  function BoundPage() {
    return <Page {...props} />;
  }
  BoundPage.preload = () => Page.preload?.();
  return BoundPage;
}

export function resourceRoutes(registry?: AppStructRegistry): RuntimeRoute[] {
  return resources.flatMap((resource) => [
    {
      path: `/${resource.slug}`,
      component: resourcePage(ResourceList, { resource, resources }),
      validateSearch: validateResourceSearch,
    },
    {
      path: `/${resource.slug}/new`,
      component: resourcePage(ResourceForm, { resource, resources, registry }),
    },
    {
      path: `/${resource.slug}/$id`,
      component: resourcePage(ResourceDetail, {
        resource,
        resources,
        registry,
      }),
    },
    {
      path: `/${resource.slug}/$id/edit`,
      component: resourcePage(ResourceForm, { resource, resources, registry }),
    },
  ]);
}
