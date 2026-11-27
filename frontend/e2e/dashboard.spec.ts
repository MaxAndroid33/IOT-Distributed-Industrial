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
