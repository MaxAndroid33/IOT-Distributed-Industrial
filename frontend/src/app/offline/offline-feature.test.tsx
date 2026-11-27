import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import OfflineFeature from "./offline-feature";

afterEach(cleanup);

describe("OfflineFeature", () => {
  it("shows local autonomy and all sync backlog states", () => {
    render(<OfflineFeature />);

    expect(screen.getByRole("heading", { name: "Offline autonomy" })).toBeInTheDocument();
    expect(screen.getByText("Local autonomy active")).toBeInTheDocument();
    for (const state of ["Retry", "Poison", "Conflict"])
      expect(screen.getAllByText(state).length).toBeGreaterThan(0);
  });

  it("shows reconnect reconciliation state", () => {
    render(<OfflineFeature view="reconnecting" />);

    expect(screen.getByText("Reconnect reconciliation")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Reconciling" })).toBeDisabled();
  });
});
