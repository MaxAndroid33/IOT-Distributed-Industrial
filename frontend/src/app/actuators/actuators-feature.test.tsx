import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import ActuatorsFeature from "./actuators-feature";

afterEach(cleanup);

describe("ActuatorsFeature", () => {
  it("separates actual, desired, and command status", () => {
    render(<ActuatorsFeature />);

    expect(screen.getByRole("table")).toBeInTheDocument();
    expect(screen.getByRole("columnheader", { name: "Actual" })).toBeInTheDocument();
    expect(screen.getByRole("columnheader", { name: "Desired" })).toBeInTheDocument();
    expect(screen.getByRole("columnheader", { name: "Command status" })).toBeInTheDocument();
  });

  it("shows all requested command states", () => {
    render(<ActuatorsFeature />);

    for (const state of ["Available", "Busy", "Pending", "Confirmed", "Indeterminate", "Failed"])
      expect(screen.getAllByText(state).length).toBeGreaterThan(0);
  });

  it("renders as a no-control simulation", () => {
    render(<ActuatorsFeature />);

    expect(screen.queryByRole("button")).not.toBeInTheDocument();
    expect(screen.getByText("Simulated state only")).toBeInTheDocument();
  });
});
