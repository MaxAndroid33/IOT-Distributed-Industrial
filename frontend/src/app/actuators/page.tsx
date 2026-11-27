import type { Metadata } from "next";

import ActuatorsFeature from "./actuators-feature";

export const metadata: Metadata = {
  title: "Actuators — Industrial IoT",
  description: "Simulated actuator state preview.",
};

export default function ActuatorsPage() {
  return <ActuatorsFeature />;
}
