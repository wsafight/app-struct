# AppStruct product roadmap

> December 2026 planning draft. No work is scheduled. Priorities and acceptance targets are proposals, not shipped features or release commitments. See the [roadmap archive](next-product-roadmap.md) for the previous plan and delivery notes.

Three questions guide this work. How can an agent prove that a business rule works after a change? Can a team try a working admin UI before deciding whether to let AppStruct manage its PostgreSQL schema? Which common tasks, from closing a ticket to approving an order and updating stock, can a developer express in the spec alone?

## Proposed delivery order

| Stage | Focus | What a user should be able to do |
| --- | --- | --- |
| 1 | Business verification for agents | Change a ticket closure rule, run scenarios on the candidate project, and inspect the results |
| 2 | Existing databases | Browse selected data without changing the source database, then opt into schema management and synchronization |
| 3 | Organization roles | Invite a support agent, assign a manager role, revoke access, and review the changes in the admin UI |
| 4 | Declarative business logic | Submit an order with its lines, then create a shipment and notify the warehouse on approval |
| 5 | Business workspaces | Configure customer details, an approval inbox, and large data processing tasks |
| 6 | Production delivery | Release to a target environment, verify the result, rehearse recovery, and add enterprise features as needed |

Stages indicate order, not version numbers. P0 addresses blockers in the first four stages. P1 expands everyday workflows. Pilot results will guide P2 investment.

## P0: Complete core workflows in real projects

### P0-01: Verify business behavior on the candidate project

**Today.** The [agent workflow](agent-workflow.md) locates declarations and compares changes. `plan` lists a fixed set of checks and does not execute custom policies. The CRM acceptance script tests a specific example, not the user's candidate project.

**Proposal.** Let projects declare actors, fixtures, actions, and expected outcomes. Select relevant scenarios from a change, run them against an isolated database, and report expected and actual results with rerun instructions. Bind the evidence to the source, plan, and build for [release review](release-review.md).

**Acceptance.** After changing `Ticket.close`, the agent verifies that a support agent can close a ticket with a reason. Missing reasons, ordinary members, cross-organization requests, and stale revisions are rejected. An intentionally incorrect rule produces a named scenario failure. Skipped checks never count as passes.

### P0-02: Browse PostgreSQL before adopting its schema

**Today.** [Read-only preview](database-preview.md) runs in the terminal. `db pull` supports table selection, draft generation, and structural comparison. [Database adoption](existing-database.md) still requires manual alignment of revision columns, module tables, and the migration baseline.

**Proposal.** Separate read-only Web browsing, adoption, and subsequent synchronization. Show only confirmed tables and columns without requiring a new revision column. During adoption, propose the smallest necessary schema changes. Flag composite keys without usable surrogates, cross-schema relations, and existing user tables for human review. Merge only confirmed changes on subsequent pulls.

**Acceptance.** A user can browse a table without `revision` in a read-only Web UI. The source schema, data, and migration history remain unchanged. Synchronizing a new column preserves handwritten access rules and labels, with conflicts left for review. Enabling writes requires a separate review.

### P0-03: Assign and revoke business roles per organization

**Today.** AppStruct supports RBAC and [organization invitations](organization-invitations.md), but invitations only accept `member`. The [admin console](admin-console.md) shows account roles without providing a way to assign support agent or manager roles.

**Proposal.** Separate global administration from organization-specific business roles. Support role selection on invitation, later changes and revocation, effective access review, and a history of the actor, organization, and roles before and after each change.

**Acceptance.** A user who is a support agent in one organization and an ordinary member in another can close tickets only in the first. Revocation takes effect on subsequent requests. Administrators complete the process in the UI without editing the database.

### P0-04: Declare actions across entities

**Today.** [Entity workflows](workflows.md) support state transitions and limited field assignments. The CRM example still uses an application-owned Rust hook to create an escalation and arrange a notification after approval.

**Proposal.** Start with typed conditions, calculations, related record creation and updates, job enqueueing, and notifications. Distinguish transactional changes from external actions that can run only after commit.

**Acceptance.** Approving an order creates a shipment and updates stock. Insufficient stock rolls back all changes and sends no notification. Retrying a completed action does not duplicate shipments or notifications. This scenario requires no handwritten Rust.

### P0-05: Create an order and its lines together

**Today.** [Aggregate line items](aggregate-line-items-rfc.md) support editing children of an existing parent, but not creating the parent and all its children together.

**Proposal.** Support joint creation, live line subtotals and order totals, server-side recalculation, and cross-row validation. Use order entry to evaluate dependent fields and multi-step forms.

**Acceptance.** A user submits multiple products at once. Duplicate products or invalid quantities identify the affected rows, preserve the draft, and leave no empty order in the database. Correcting the input creates one order whose server total matches the preview.

## P1: Improve everyday operations

| Capability | First acceptance scenario |
| --- | --- |
| Approval inbox | Handle multiple approval levels, joint sign-off, and reassignment; inspect reminders, overdue items, and history |
| Data scope | Apply personal, department, descendant department, or custom scope consistently to lists, metrics, and exports |
| Related data and reporting | Query line items through customer orders, aggregate across entities, and drill into records with matching filters |
| Bulk import | Insert or update Excel rows by business key, preview duplicates and merges, and retry failed rows separately |
| Declarative layouts | Assemble customers, deals, and tickets using columns, tabs, and master-detail sections without writing an entire React page |
| Background batches | Close the page while a task continues, return to inspect progress, pause it, and resume |
| Agent impact analysis | Identify API compatibility changes, related tests, and handwritten dependencies; flag what static analysis cannot determine |
| Deployment execution | After [release approval](release-review.md), an authorized job deploys to a target environment, reports status, and rehearses application rollback; handle database recovery separately |

## P2: Prioritize based on pilot demand

- **Enterprise identity and billing:** organization SSO policies, SAML, SCIM, seat and usage billing, plan bundles, and reconciliation.
- **Files and localization:** resumable multipart uploads, previews, version history, runtime language switching, and multilingual business fields.
- **Operations and integrations:** centralized log search, business alerts, restore drills, reusable connectors, and integration templates.
- **Development and evaluation:** editor language services, model diagrams, rule navigation, and an online example without a local install.
- **AI Workbench Starter:** connect submission, credit reservation, external inference, progress, results, and failure refunds. Verify that retries do not double-charge.

MySQL, GraphQL, a full drag-and-drop page builder, native mobile apps, and a general BPMN engine are not near-term priorities.

## Validate priorities with users

Run opt-in pilots using [product journey records](product-journeys.md). The following are proposed targets, not measured results. Track elapsed time, first-attempt completion, retries, assistance, and failure reasons. Record installation, environment setup, and external service waits separately. Reorder work based on recurring obstacles to completion.

| Journey | Proposed acceptance target |
| --- | --- |
| Existing PostgreSQL to read-only admin | With the CLI installed and a read-only connection ready, show the first rows in a browser within three minutes of starting table selection |
| New multi-tenant CRM | With the toolchain ready, complete a first ticket action in each of two organizations within 15 minutes of project creation |
| Agent rule change | Run existing project scenarios and report failures without requiring a human to write additional test scripts |
| Member onboarding | Invite a member, assign a role, and verify access without direct database edits |
| Order processing | Create lines, approve, ship, and notify without handwritten Rust, with reproducible failure cases |
| First release | Follow the [deployment guide](deployment.md) to release, check health, perform a business operation, rehearse recovery, and retain results |
