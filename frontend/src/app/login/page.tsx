import type { Metadata } from "next";

import LoginFeature from "./login-feature";

export const metadata: Metadata = {
  title: "Sign in — Industrial IoT",
  description: "Simulated sign-in state preview.",
};

export default function LoginPage() {
  return <LoginFeature />;
}
