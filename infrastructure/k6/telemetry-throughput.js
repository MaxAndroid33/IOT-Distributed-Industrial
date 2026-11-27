import http from "k6/http";
import { check, sleep } from "k6";

const edgeUrl = __ENV.EDGE_URL || "http://127.0.0.1:8081";

export const options = {
  scenarios: {
    edge_availability_throughput: {
      executor: "ramping-arrival-rate",
      startRate: 10,
      timeUnit: "1s",
      preAllocatedVUs: 20,
      maxVUs: 100,
      stages: [
        { duration: "30s", target: 50 },
        { duration: "2m", target: 100 },
        { duration: "30s", target: 10 },
      ],
    },
  },
  thresholds: {
    http_req_failed: ["rate<0.01"],
    http_req_duration: ["p(95)<500"],
  },
};

export default function () {
  const response = http.get(`${edgeUrl}/ready`, {
    headers: { Accept: "application/json" },
  });

  check(response, {
    "edge readiness returned 200": (result) => result.status === 200,
  });
  sleep(0.05);
}
