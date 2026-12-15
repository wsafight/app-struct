import { expect, test } from "@playwright/test";

test("support agents must enter a reason to close a resolved ticket", async ({ page }) => {
  await page.goto("/login");
  await page.getByLabel("Email").fill("agent@example.test");
  await page.getByLabel("Password").fill("correct-horse-battery");
  await page.getByRole("button", { name: "Sign in" }).click();
  await page.getByRole("combobox", { name: "Current organization" }).selectOption({ label: "Alpha" });
  const ticket = process.env.CRM_TEST_TICKET;
  await page.getByRole("link", { name: "Assigned to me" }).click();
  await expect(page.getByRole("heading", {name: "Assigned to me (1)"})).toBeVisible();
  await expect(page.getByRole("button", {name: "Close", exact: true})).toBeVisible();
  await page.goto(`/tickets/${ticket}`);
  await page.getByRole("button", { name: "Close", exact: true }).click();
  const form = page.locator("form.workflow-input");
  const submit = form.locator('button[type="submit"]');
  await submit.click();
  await expect(form).toBeVisible();
  await form.getByRole("textbox").fill("Verified by customer");
  const response = page.waitForResponse((item) =>
    item.url().endsWith(`/tickets/${ticket}/_transitions/close`) && item.request().method() === "POST",
  );
  await submit.click();
  expect(await (await response).json()).toMatchObject({ status: "closed", close_reason: "Verified by customer" });
  await expect(form).not.toBeVisible();
  await expect(page.getByText("Verified by customer", { exact: true })).toBeVisible();
  await page.getByRole("link", { name: "North", exact: true }).click();
  const related = page.locator(".related-documents");
  await related.getByRole("link", { name: /Support Tickets .* · 2/ }).click();
  await expect(page.getByText("Browser request", {exact: true}).first()).toBeVisible();
  expect(new URL(page.url()).searchParams.get("filter[account_id]")).toBeTruthy();
  await page.goBack();
  await expect(related).toBeVisible();
  await page.getByRole("button", {name: "Search resources"}).click();
  const search = page.getByRole("searchbox", {name: "Search resources"});
  await search.fill("Browser request");
  await search.press("Enter");
  await page.getByRole("dialog").getByRole("link", {name: "Browser request"}).click();
  await expect(page).toHaveURL(new RegExp(`/tickets/${ticket}$`));
  await page.getByRole("link", {name:"Tasks and results"}).click();
  await expect(page.getByRole("cell", {name:"62", exact:true})).toBeVisible();
});
