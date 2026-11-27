# k6 Local Load Foundations

These scripts require k6 only in disposable local environments. They use public health, readiness, and preview routes and contain no credentials.

- `telemetry-throughput.js`: ramping Edge readiness throughput up to 100 requests/second.
- `dashboard-100-users.js`: ramping public dashboard preview traffic up to 100 virtual users.

The telemetry script is an availability foundation, not evidence of device ingestion or end-to-end telemetry delivery.

Run syntax inspection in Docker:

```powershell
docker run --rm -v "${PWD}:/work" -w /work grafana/k6:1.0.0 inspect infrastructure/k6/telemetry-throughput.js
docker run --rm -v "${PWD}:/work" -w /work grafana/k6:1.0.0 inspect infrastructure/k6/dashboard-100-users.js
```
