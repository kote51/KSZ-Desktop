# ADR-007: Managed child-process lifecycle

- Status: Accepted
- Date: 2026-12-31

## Context

KSZ Desktop must control Flowseal and Mihomo without shell-command ambiguity, duplicate process ownership, or unbounded shutdown waits. The platform-neutral orchestration core must remain separate from Windows-specific process and engine behavior.

## Decision

Introduce a dedicated process runtime crate with an explicit process specification and an owned child handle. Arguments are passed directly to the executable without invoking a shell. Working directory and environment overrides are explicit. Standard input/output/error are detached from the parent to avoid pipe back-pressure in the initial lifecycle layer.

The handle exposes process identity, non-blocking exit observation, bounded natural-exit waiting, and forceful termination after a grace period. Dropping a handle does not claim that its child has stopped; owners must explicitly stop and confirm exit.

## Safety boundaries

- No automatic elevation, service creation/deletion, driver installation/removal, firewall edits, route changes, or DNS changes.
- No shell execution or interpolated command strings.
- No credentials or subscription URLs in arguments or diagnostic output.
- Engine adapters must validate executable paths and configuration before launch.
- A force-kill is a last-resort fallback and must be recorded as such by the caller.

## Consequences

This supplies a small, testable process primitive for later Flowseal and Mihomo adapters. It is not yet a Windows Job Object implementation, service controller, graceful engine shutdown protocol, or full production process supervisor. Child-tree containment and crash recovery remain future work.
