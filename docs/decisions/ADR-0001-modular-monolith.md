# ADR-0001: Modular Monolith and Server-Role Entry Points

- Status: Proposed
- Date: 2026-11-27
- Deciders: Human approval required

## Context

The platform must distinguish Central, Edge, and Device authority without unnecessarily creating a microservice per module.

## Decision

Use a Rust workspace with role-specific binary entry points and shared crates, rather than separate runtime microservices for every module. Each entry point may share infrastructure crates but must preserve role-specific authority and configuration.

## Alternatives considered

- Separate microservices for every module: rejected for initial complexity.
- Three fully independent repositories: rejected until ownership and integration need are proven.
- Axum: rejected by the fixed technology decision.

## Consequences

- A shared workspace reduces contract drift and build setup complexity.
- Runtime boundaries still need explicit module ownership and deployment configuration.
- Shared contracts and migrations require coordinated review.

## Architecture invariants preserved

- Device remains the physical authority.
- Edge and Central remain projections or coordinators.
- Offline operation and outbox/inbox behavior remain possible.

## Approval

- [ ] Human approval recorded
