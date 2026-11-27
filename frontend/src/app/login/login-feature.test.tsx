import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";

import LoginFeature from "./login-feature";

afterEach(cleanup);

describe("LoginFeature", () => {
  it("validates required fields accessibly", async () => {
    const user = userEvent.setup();
    render(<LoginFeature />);

    await user.click(screen.getByRole("button", { name: "Preview sign-in" }));

    expect(screen.getByText("Enter an operator ID.")).toBeInTheDocument();
    expect(screen.getByText("Enter a passcode.")).toBeInTheDocument();
  });

  it("shows a simulated loading state", async () => {
    const user = userEvent.setup();
    render(<LoginFeature />);

    await user.type(screen.getByLabelText("Operator ID"), "operator-01");
    await user.type(screen.getByLabelText("Passcode"), "demo-only");
    await user.click(screen.getByRole("button", { name: "Preview sign-in" }));

    expect(screen.getByRole("status")).toHaveTextContent("Checking simulated sign-in");
  });

  it("shows a simulated error for the denied passcode", async () => {
    const user = userEvent.setup();
    render(<LoginFeature />);

    await user.type(screen.getByLabelText("Operator ID"), "operator-01");
    await user.type(screen.getByLabelText("Passcode"), "denied");
    await user.click(screen.getByRole("button", { name: "Preview sign-in" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Simulated access denied");
  });
});
