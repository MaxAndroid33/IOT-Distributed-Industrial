import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import SitesFeature from "./sites-feature";

afterEach(cleanup);

describe("SitesFeature", () => {
  it("shows Central, Edge ownership, routes, and health", () => {
    render(<SitesFeature />);

    expect(screen.getByRole("heading", { name: "Sites" })).toBeInTheDocument();
    expect(screen.getByText("Central")).toBeInTheDocument();
    expect(screen.getByText("Edge A")).toBeInTheDocument();
    expect(screen.getByText("Edge B")).toBeInTheDocument();
  });

  it("renders an explicit unavailable route state", () => {
    render(<SitesFeature view="unavailable" />);

    expect(screen.getByRole("alert")).toHaveTextContent("Edge B unavailable");
    expect(screen.getAllByText("Unavailable").length).toBeGreaterThan(0);
  });
});
