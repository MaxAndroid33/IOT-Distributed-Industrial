import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import TelemetryFeature from "./telemetry-feature";

afterEach(cleanup);

describe("TelemetryFeature", () => {
  it("renders a loading state", () => {
    render(<TelemetryFeature view="loading" />);

    expect(screen.getByRole("status", { name: "Loading telemetry" })).toBeInTheDocument();
    expect(screen.getAllByText("Loading preview").length).toBeGreaterThan(0);
  });

  it("renders an error state", () => {
    render(<TelemetryFeature view="error" />);

    expect(screen.getByRole("alert")).toHaveTextContent("Telemetry unavailable");
  });

  it("renders an offline state", () => {
    render(<TelemetryFeature view="offline" />);

    expect(screen.getByRole("alert")).toHaveTextContent("Offline preview");
    expect(screen.getAllByText("Offline").length).toBeGreaterThan(0);
  });
});
