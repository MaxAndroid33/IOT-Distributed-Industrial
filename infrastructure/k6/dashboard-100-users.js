import http from "k6/http";
import { check, sleep } from "k6";

const dashboardUrl = __ENV.DASHBOARD_URL || "http://127.0.0.1:3000";

export const options = {
  scenarios: {
    public_dashboard_preview: {
      executor: "ramping-vus",
      startVUs: 0,
      stages: [
        { duration: "30s", target: 100 },
        { duration: "3m", target: 100 },
        { duration: "30s", target: 0 },
      ],
      gracefulRampDown: "10s",
    },
  },
  thresholds: {
    http_req_failed: ["rate<0.02"],
    http_req_duration: ["p(95)<1500"],
  },
};

const publicPaths = ["/", "/telemetry", "/actuators", "/login"];

export default function () {
  const path = publicPaths[Math.floor(Math.random() * publicPaths.length)];
  const response = http.get(`${dashboardUrl}${path}`, {
    headers: { Accept: "text/html" },
  });

  check(response, {
    "dashboard route returned 200": (result) => result.status === 200,
  });
  sleep(1);
}
