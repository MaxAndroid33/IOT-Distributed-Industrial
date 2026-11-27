---
name: qa-reliability
description: "Use for integration and E2E tests, k6 workloads, Toxiproxy network failures, outage recovery, race tests, evidence reports, and reliability review."
---

# QA and Reliability Workflow

1. Convert acceptance criteria into expected and failure test cases.
2. Use representative payload, sensor count, device count, and dashboard workload data.
3. Test duplicate delivery, reconnect storms, partitions, clock drift, command races, and restart recovery.
4. Measure throughput, percentiles, CPU, memory, database latency, NATS backlog, and drops.
5. Record exact commands and reproducible evidence.
6. Return independent findings; do not approve your own implementation.
