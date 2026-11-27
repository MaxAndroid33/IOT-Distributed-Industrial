import { expect, test } from "@playwright/test";

const servers = [
  { name: "central", port: 8080 },
  { name: "edge", port: 8081 },
  { name: "device", port: 8082 },
];

test("renders a 3 / 3 healthy dashboard", async ({ page }) => {
  for (const server of servers) {
    await page.route(`http://127.0.0.1:${server.port}/health`, (route) =>
      route.fulfill({ json: { role: server.name, status: "healthy" } }),
    );
    await page.route(`http://127.0.0.1:${server.port}/ready`, (route) =>
      route.fulfill({ json: { role: server.name, ready: true } }),
    );
  }

  await page.goto("/");

  await expect(page.getByRole("heading", { name: "System overview" })).toBeVisible();
  await expect(page.getByText("3 / 3")).toBeVisible();
  await expect(page.getByRole("region", { name: "Server health" })).toBeVisible();
  await expect(page.locator(".status-ready")).toHaveCount(3);
});

test("renders the simulated telemetry route", async ({ page }) => {
  await page.goto("/telemetry");

  await expect(page.getByRole("heading", { name: "Telemetry" })).toBeVisible();
  await expect(page.getByText("Simulated data")).toBeVisible();
  await expect(page.getByRole("table")).toBeVisible();
  await expect(page.getByText("Line A pressure")).toBeVisible();
  await expect(page.getByRole("tab", { name: "1 hour" })).toHaveAttribute("aria-selected", "true");
  await page.getByRole("tab", { name: "24 hours" }).click();
  await expect(page.getByText("Historical series not connected")).toBeVisible();
});

test("validates and previews sign-in without authentication", async ({ page }) => {
  await page.goto("/login");

  await expect(page.getByRole("heading", { name: "Local access preview" })).toBeVisible();
  await page.getByRole("button", { name: "Preview sign-in" }).click();
  await expect(page.getByText("Enter an operator ID.")).toBeVisible();
  await expect(page.getByText("Enter a passcode.")).toBeVisible();

  await page.getByLabel("Operator ID").fill("operator-01");
  await page.getByLabel("Passcode").fill("denied");
  await page.getByRole("button", { name: "Preview sign-in" }).click();
  await expect(page.getByText("Simulated access denied", { exact: true })).toBeVisible();
});

test("renders separated actuator and command states", async ({ page }) => {
  await page.goto("/actuators");

  await expect(page.getByRole("heading", { name: "Actuators" })).toBeVisible();
  await expect(page.getByRole("table")).toBeVisible();
  await expect(page.getByRole("columnheader", { name: "Actual" })).toBeVisible();
  await expect(page.getByRole("columnheader", { name: "Desired" })).toBeVisible();
  await expect(page.getByRole("columnheader", { name: "Command status" })).toBeVisible();
  await expect(page.getByText("Simulated state only")).toBeVisible();
  await expect(page.locator("main button")).toHaveCount(0);
});

test("renders offline autonomy and sync backlog states", async ({ page }) => {
  await page.goto("/offline");

  await expect(page.getByRole("heading", { name: "Offline autonomy" })).toBeVisible();
  await expect(page.getByText("Local autonomy active")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Sync backlog" })).toBeVisible();
  await expect(page.getByText("Retry", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Poison", { exact: true })).toBeVisible();
  await expect(page.getByText("Conflict", { exact: true })).toBeVisible();
  await expect(page.getByText("Simulated data")).toBeVisible();

  await page.getByRole("button", { name: "Reconnect and reconcile" }).click();
  await expect(page.getByText("Reconnect reconciliation")).toBeVisible();
  await expect(page.getByRole("button", { name: "Reconciling" })).toBeDisabled();
});

test("renders the sites topology and explicit unavailable state", async ({ page }) => {
  await page.goto("/sites");

  await expect(page.getByRole("heading", { name: "Sites" })).toBeVisible();
  await expect(page.getByText("Central", { exact: true })).toBeVisible();
  await expect(page.getByText("Edge A", { exact: true })).toBeVisible();
  await expect(page.getByText("Edge B", { exact: true })).toBeVisible();
  await expect(page.getByText("Unavailable", { exact: true })).toBeVisible();
  await expect(page.getByText("Simulated data")).toBeVisible();
});
