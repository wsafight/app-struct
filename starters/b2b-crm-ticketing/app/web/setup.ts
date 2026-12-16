import { configureUI } from "@appstruct/ui";

configureUI({
  title: "B2B CRM",
  dashboardList: { resource: "app::Ticket", title: "Recent tickets" },
  resources: {
    "app::Ticket": {
      columns: ["subject", "account_id", "priority", "status", "created_at"],
      sort: "-created_at",
      groups: {
        Ticket: ["subject", "account_id", "assignee_id", "priority", "status"],
        Resolution: ["description", "close_reason", "attachments"],
      },
    },
  },
});
