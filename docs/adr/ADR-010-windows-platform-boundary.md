# ADR-010: Windows platform API boundary

- Status: Accepted
- Date: 2027-01-01

## Context

The orchestration core must remain platform-neutral. Windows process inspection
uses Win32 handles and APIs and must not be embedded in the core or exposed as
Windows types to callers.

## Decision

Move read-only Windows process identity inspection and revalidation into
`ksz-platform::windows_process`. The module returns the platform-neutral
`ksz-process::ProcessIdentity` value. Add query-only Service Control Manager
status inspection in `ksz-platform::windows_service`; it must not expose
service-control operations. The platform crate may depend on the
process contract crate, but the process runtime must not depend on the platform
crate.

The existing process-launch primitive and private Job Object remain in
`ksz-process` for now because they operate on the retained `std::process::Child`
handle. Their later extraction must preserve handle ownership and kill-on-close
semantics.

## Safety boundary

- Process inspection requests query-only access.
- Inspection does not suspend, terminate, assign, or otherwise mutate a target.
- Identity revalidation is required before any future attached-process control.
- No service control, driver changes, route/DNS/proxy edits, or Flowseal process
  changes are introduced by this boundary refactor.

## Consequences

- Windows-specific process identity code is owned by `ksz-platform`.
- `ksz-core` remains free of Windows types and Win32 dependencies.
- The process crate remains the owner of child lifecycle and Job Object handles.
- Windows CI must compile the new dependency direction; Ubuntu CI verifies that
  the platform-neutral public surface remains buildable.
- Service inspection, named-pipe transport, and full Job Object extraction are
  still outstanding work before roadmap deliverable 9 can be marked complete.
