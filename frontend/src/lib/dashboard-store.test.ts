import { describe, expect, it } from "vitest";
import { useDashboardStore } from "./dashboard-store";

describe("dashboard store", () => {
  it("stores the last successful synchronization time", () => {
    useDashboardStore.getState().setLastSyncedAt("12:34:56");

    expect(useDashboardStore.getState().lastSyncedAt).toBe("12:34:56");
  });
});
