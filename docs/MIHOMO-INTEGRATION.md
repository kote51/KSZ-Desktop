# Mihomo integration plan

## Current repository state

The desktop UI currently discovers common Mihomo process names and displays a process-presence indicator. This is read-only discovery only. There is no Mihomo Core launcher, authenticated controller client, persistent profile store, subscription updater, YAML validator, proxy selector, or connection health check.

The Profiles and Subscriptions pages are placeholders. Do not present them as functional until each workflow is implemented and tested.

## Delivery order

### M1 — Profile storage and local configuration
- Define a versioned profile metadata model independent of the UI.
- Store profiles under the KSZ user data directory, separately from application binaries and logs.
- Support add, inspect, rename, duplicate, select, export, and delete with explicit confirmation.
- Keep imported source files immutable; edit a managed copy.
- Back up the current active profile before replacement.
- Never put credentials, proxy passwords, UUIDs, subscription URLs, or controller secrets in logs.

Acceptance: profile operations survive restart; invalid paths and duplicate IDs are rejected; deletion cannot escape the profile directory.

### M2 — Subscription lifecycle
- Add subscription URL and a non-secret display name.
- Fetch only on explicit user action initially; apply bounded connect/read timeouts and response-size limits.
- Validate URL scheme and reject local-file, loopback, link-local, and private-network targets by default to reduce SSRF risk.
- Keep the previous downloaded snapshot if a refresh fails.
- Show last successful update, result, and sanitized error.
- Do not silently activate newly downloaded content.

Acceptance: timeout, HTTP error, malformed content, and oversized response preserve the previous working snapshot.

### M3 — Mihomo configuration validation
- Treat the Mihomo Core validator as authoritative; do not assume generic YAML parsing proves a config is valid.
- Manage a verified Mihomo Core binary with recorded version and SHA-256 before invoking it.
- Validate a temporary candidate config with a bounded process timeout.
- Do not overwrite or activate the current config unless validation succeeds.
- Redact process output before diagnostics and never log raw config content.

Acceptance: valid config passes; invalid config is rejected with a sanitized diagnostic; the active config remains unchanged on failure.

### M4 — Controller and proxy selection
- Bind the controller to loopback only unless the user explicitly configures otherwise.
- Generate and store a controller secret using Windows-protected storage; never place it in command-line arguments or logs.
- Restrict controller requests to the expected local endpoint and authenticate every request.
- Read proxy groups and available nodes from the controller; allow selection only from returned entries.
- Verify selected proxy state after a change.

Acceptance: unauthenticated access fails; arbitrary URLs cannot be supplied as controller targets; selected proxy state is confirmed by a follow-up read.

### M5 — Connection health and diagnostics
- Distinguish process presence, controller availability, proxy selection, and actual connectivity.
- Probe through the selected proxy with bounded timeouts and explicit DNS/TCP/TLS/HTTP stages.
- Report IPv4 and IPv6 behavior separately.
- Never label a connection as working solely because the process or controller responds.

Acceptance: a failed probe is reported with its stage; the UI cannot show connected without a successful end-to-end probe.

### M6 — Safe activation and rollback
- Snapshot the active profile and relevant network state before a requested switch.
- Stage candidate config separately, validate it, then ask the managed Mihomo instance to reload or restart using a documented control path.
- Verify controller health and a real proxied request after activation.
- Restore the previous config and state if activation fails; do not destructively clean up unrelated routes, adapters, or processes.

Acceptance: injected failures at each transition restore the previous known-good profile and leave a diagnostic record.

## Safety and scope

- Mihomo remains independent from Flowseal DPI; no edits to DPI strategies or WinDivert configuration.
- Never attach to or terminate an unrelated Mihomo process without verified ownership and explicit consent.
- No automatic subscription refresh or automatic profile activation until the user-facing controls and rollback path are tested.
- No success/connected status from process-name matching alone.
- Keep all work on work/ksz-desktop-bootstrap; do not change main or the product version.
