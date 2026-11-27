# Architecture Baseline

## System roles

### Central Server

Owns organizations, global identity and access policy, the site and edge registry, the device registry, ownership, grants, and coordination data.

### Edge/Site Server

Owns site-local operations, local user and permission projections, device fleet state projections, telemetry aggregation, command projection, and local dashboard access.

### Device Server

Owns local identity and grants, physical state, actuator execution, sensor acquisition, local persistence, and offline operation.

## Authority boundaries

- Device Server is authoritative for physical state and actuator execution.
- Edge and Central are projections or coordinators and cannot directly manipulate hardware.
- Ownership remains with the designated Edge; cross-edge access is authorization and routing only.
- Offline operation is based on cached, signed, unexpired grants.

## Initial topology

```text
Browser
  ├── HTTPS/API ──> Central or Edge
  └── NATS WebSocket ──> Central or Edge

Central ── gateway ── Edge A ── leaf ── Device 1
                 └── Edge B ── leaf ── Device 2
```

The diagram does not imply alternate physical reachability. Independent network paths, power domains, and failure domains must be documented explicitly.

## Synchronization

- Use outbox/inbox and idempotent event processing.
- Delivery is at-least-once, never claimed exactly-once.
- Local state changes and durable synchronization records commit transactionally.
- Reconciliation is required for indeterminate command outcomes.

## Pending decisions

- Central/Edge/Device crate and modular-boundary design.
- Central/Edge gateway and Device leaf NATS topology.
- JetStream stream placement and replication.
- TimescaleDB suitability after workload benchmarks.
- Browser credential issuance and refresh.
