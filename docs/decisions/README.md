# Architecture Decision Records

Every important architectural change requires an ADR and explicit human approval.

## ADR format

```markdown
# ADR-NNN: Title

- Status: Proposed | Accepted | Rejected | Superseded
- Date: YYYY-MM-DD
- Deciders:

## Context

## Decision

## Alternatives considered

## Consequences

## Architecture invariants preserved

## Approval

- [ ] Human approval recorded
```

## Initial decision backlog

1. Modular monolith boundaries across Central, Edge, and Device.
2. Central/Edge gateway and Edge/Device leaf topology.
3. Central, Edge, and Device database separation and ownership.
4. NATS subject namespace and stream placement.
5. Browser NATS WebSocket credential model.
6. TimescaleDB adoption based on representative benchmarks.
7. Offline grant issuance, rotation, and revocation handling.
