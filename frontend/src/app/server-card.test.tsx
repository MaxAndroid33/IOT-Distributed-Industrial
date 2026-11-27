import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import ServerCard from "./server-card";

describe("ServerCard", () => {
  it("renders a healthy ready server", () => {
    render(
      <ServerCard
        name="Central"
        url="http://127.0.0.1:8080"
        snapshot={{ health: { role: "central", status: "healthy" }, readiness: { role: "central", ready: true } }}
        isLoading={false}
        isFetching={false}
        isError={false}
        browserOffline={false}
        onRetry={vi.fn()}
      />,
    );

    expect(screen.getByRole("heading", { name: "Central" })).toBeInTheDocument();
    expect(screen.getAllByText("Ready")).toHaveLength(2);
    expect(screen.getByText("healthy")).toBeInTheDocument();
  });
});
