import type { Metadata } from "next";

import TelemetryFeature from "./telemetry-feature";

export const metadata: Metadata = {
  title: "Telemetry — Industrial IoT",
  description: "Simulated industrial telemetry view.",
};

export default function TelemetryPage() {
  return <TelemetryFeature />;
}
