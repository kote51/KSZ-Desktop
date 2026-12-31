# ADR-009: Process instance identity and PID-reuse protection

- Status: Accepted
- Date: 2026-12-31

## Context

Windows process identifiers are reusable. A PID observed during discovery may
refer to a different process by the time KSZ attempts to inspect or control it.
Executable name or path alone is also insufficient evidence of instance identity.

## Decision

Represent process identity using all three fields:

- PID;
- OS-reported process creation timestamp (kept as opaque 100-nanosecond ticks
  since the Windows epoch);
- canonical executable path obtained from the process handle.

Before an operation against an attached process, the Windows adapter must reopen
the process, re-read its creation time and executable path, and compare the
complete identity. A mismatch invalidates the observation and the adapter must
not perform the requested control operation. PID alone must never be used as a
durable ownership key.

This identity evidence does not grant stop permission. The existing
OwnedOnly-by-default policy remains in force. Attached instances require a
separate verified control contract and explicit authorization where applicable.

## Consequences

- The platform-neutral process crate now provides a typed identity value and
  exact-match predicate.
- Unit tests cover PID reuse and executable-image mismatch.
- Actual Windows handle acquisition, access-right minimization, revalidation
  immediately before control, signature verification, and service ownership
  detection remain platform-adapter work.
- Flowseal service/standalone classification is still read-only and must not
  imply that KSZ owns or may stop a service-managed process.

## Validation

Cross-platform unit tests verify exact identity matching and reject changed
creation timestamps or executable paths. Windows integration tests are still
required to prove that OS-derived identity is collected and revalidated without
races.
