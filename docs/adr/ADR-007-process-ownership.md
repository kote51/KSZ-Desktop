# ADR-007: Explicit process ownership and stop authorization

- Status: Accepted
- Date: 2026-12-31

## Context

KSZ Desktop must coexist with Flowseal, Mihomo, and third-party clients that may
already be running. A process found by name or executable path is not necessarily
owned by KSZ. Stopping an unrelated or user-managed process during a mode change
would violate the engine-isolation and safe-transition requirements.

## Decision

Represent process ownership explicitly:

- **Owned** — spawned by the current KSZ runtime and tracked through its child
  handle. KSZ may stop it.
- **AttachedVerified** — pre-existing process whose executable identity and
  supported control interface have been verified. It is not stopped by default;
  stopping requires an explicit opt-in operation.
- **Foreign** — discovered but not safely claimable. KSZ must never stop it.

The default stop permission is OwnedOnly. Process discovery, matching a process
name, or matching an executable path does not independently establish ownership.
Adapters must retain evidence for verified attachment and must not infer that a
Windows service or driver belongs to KSZ.

## Consequences

- Mode transitions cannot terminate arbitrary Flowseal/Mihomo instances.
- Attach and stop are separate capabilities.
- A verified external instance can be controlled only through its documented
  authenticated API/IPC contract; process termination is not the default.
- Windows service and driver lifecycle remain outside routine process stopping.
- Platform adapters must add identity validation and race-resistant process
  handling before this contract can be considered production-ready.

## Validation

Unit tests cover the stop-permission matrix. Windows integration tests are still
required for process identity, PID reuse, service-owned processes, and process
tree containment.
