# KSZ Desktop — product roadmap

**Branch:** `work/ksz-desktop-bootstrap`  
**Platform target:** Windows 10/11 x64  
**Current product state:** engineering scaffold; no production desktop app, installer, updater, or public portal yet.  
**Plan size:** 64 deliverables in 8 phases.  
**Status rule:** `[x]` means implemented in the repository and covered by available checks; `[ ]` means not complete. A design document alone does not count as an implemented feature.

## Product goal

KSZ Desktop is a Windows control application that lets the user independently operate Flowseal DPI and a VPN engine, or run both together. The first native VPN backend is Mihomo Core. Other clients are integrated only through a verified API, IPC, named-pipe, or CLI adapter. The product must preserve user configuration, avoid taking over unrelated processes, and recover safely from failed mode changes.

## Phase 1 — Core, lifecycle, and engineering foundation (8 deliverables)

1. [x] **Rust workspace and crate boundaries.** Separate platform-neutral policy from process and Windows-specific integration. *Done when:* workspace builds and crate responsibilities are documented.
2. [x] **Operating-mode model.** Represent DPI only, DPI + VPN, and VPN only as explicit desired engine states. *Done when:* each mode maps deterministically to enabled engines.
3. [x] **Engine adapter contract.** Define start, stop, state, and health-check operations. *Done when:* core adapters implement the typed contract.
4. [x] **Mode transition supervisor.** Plan starts before stops, validate health, and roll back newly started engines after failure. *Done when:* unit tests cover successful transitions and rollback.
5. [x] **Safe process-launch primitive.** Launch an explicit executable with separate arguments, working directory, and environment; do not invoke a shell. *Done when:* process crate tests pass.
6. [x] **Process ownership policy.** Distinguish KSZ-owned, verified-attached, and foreign processes; default stop permission is owned-only. *Done when:* permission-matrix tests pass.
7. [x] **Architecture and safety decisions.** Record engine isolation, Flowseal compatibility, network transaction, backend, and process ownership decisions. *Done when:* ADRs are versioned and consistent.
8. [x] **Continuous integration baseline.** Run formatting, workspace tests, and Clippy on Windows and Ubuntu. *Done when:* both CI matrix jobs pass on the current implementation baseline.

## Phase 2 — Windows engine adapters (10 deliverables)

9. [ ] **Windows platform crate.** Isolate Windows APIs, process inspection, service queries, named pipes, and Job Objects from the core. *Done when:* Windows-only code compiles in CI without leaking platform types into core.
10. [ ] **Executable identity verification.** Validate canonical executable path, file identity/signature where available, and process creation identity; handle PID reuse. *Done when:* tests prove a reused PID cannot inherit stale ownership.
11. [ ] **Process-tree containment.** Use Windows Job Objects for KSZ-owned child trees with explicit safe-close semantics. *Done when:* child processes are contained and unrelated processes are never assigned or terminated.
12. [ ] **Existing Flowseal discovery.** Detect installation paths, version, strategy files, service mode, and standalone mode without changing anything. *Done when:* read-only detection works against supported Flowseal layouts.
13. [ ] **Flowseal service/standalone distinction.** Identify service-owned and user-launched instances; do not treat a matching process name as ownership. *Done when:* KSZ reports ownership and control capability separately.
14. [ ] **Flowseal DPI adapter.** Start, observe, health-check, and stop only the instance KSZ owns, preserving user strategies and hostlists. *Done when:* repeated start/stop cycles do not duplicate instances or rewrite user data.
15. [ ] **Mihomo binary management.** Locate or install a verified Mihomo Core binary and record its version and hash. *Done when:* binary provenance and version are visible before launch.
16. [ ] **Mihomo process adapter.** Start and supervise Mihomo with explicit config and working directory, without exposing secrets in command-line arguments. *Done when:* start, crash detection, and bounded stop pass Windows tests.
17. [ ] **Mihomo controller client.** Use authenticated loopback controller access with secret redaction and strict endpoint validation. *Done when:* unauthenticated requests fail and secrets never appear in logs.
18. [ ] **Third-party client adapter interface.** Support only clients with documented and verified IPC/API/CLI contracts. *Done when:* each supported client has a capability matrix and integration tests; no generic compatibility claim.

## Phase 3 — Network safety and coexistence (9 deliverables)

19. [ ] **Network-state snapshot.** Capture relevant interfaces, routes, DNS, proxy settings, and adapter state before a requested change. *Done when:* snapshot is readable and does not mutate the system.
20. [ ] **Network change transaction.** Apply, verify, and roll back a set of changes as one transaction. *Done when:* injected failures restore the prior known-good state.
21. [ ] **Endpoint bypass.** Prevent VPN endpoint and controller traffic from being routed into the tunnel it controls. *Done when:* endpoint reachability remains during connect, reconnect, and disconnect.
22. [ ] **DNS handling.** Detect active DNS configuration and apply only explicitly requested changes with rollback. *Done when:* DNS is restored after failure and on normal disconnect.
23. [ ] **IPv4/IPv6 validation.** Test both address families and avoid silently black-holing IPv6 when the selected engine cannot carry it. *Done when:* route and leak tests cover dual-stack and IPv4-only networks.
24. [ ] **Flowseal WinDivert compatibility.** Detect required driver/service state without uninstalling or deleting it during ordinary mode switching. *Done when:* DPI-only start/stop leaves driver installation intact.
25. [ ] **Mihomo TUN compatibility.** Validate TUN permissions, route ownership, DNS behavior, and cleanup. *Done when:* TUN can be enabled and disabled without stale routes or adapters.
26. [ ] **Flowseal + Mihomo coexistence.** Test WinDivert and TUN together on supported Windows builds and document known conflicts. *Done when:* real traffic tests pass or a safe incompatibility is reported before activation.
27. [ ] **Network recovery guard.** Detect partial shutdown, stale routes, and failed rollback; offer a clear recovery action without destructive automatic cleanup. *Done when:* simulated failures leave a recoverable, diagnosable state.

## Phase 4 — Profiles, imports, and data durability (7 deliverables)

28. [ ] **Persistent data layout.** Store application binaries separately from profiles, subscriptions, rules, geodata, and logs. *Done when:* uninstall/upgrade behavior can preserve user data by policy.
29. [ ] **Profile manager.** Create, edit, duplicate, select, export, and delete user profiles with confirmation. *Done when:* profile operations survive application restart.
30. [ ] **Universal link import.** Parse supported VPN link formats through provider-specific parsers and report unsupported schemes clearly. *Done when:* every supported format has fixtures and round-trip tests.
31. [ ] **Subscription manager.** Add URL, update on demand, show last refresh and errors, and preserve the previous working snapshot after a failed update. *Done when:* failed refresh never destroys the active profile.
32. [ ] **Config validation and migration.** Validate imported files, version the internal schema, and migrate older data with backups. *Done when:* migration tests cover supported prior schema versions and rollback.
33. [ ] **Backup and restore.** Back up profiles, preferences, rules, and subscription metadata while excluding secrets from diagnostics. *Done when:* a backup can be restored on a clean installation.
34. [ ] **Secret storage.** Store credentials and controller secrets using Windows-protected storage; never write them to plain logs. *Done when:* access is scoped to the current user and redaction tests pass.

## Phase 5 — Desktop application and diagnostics (8 deliverables)

35. [ ] **Desktop shell.** Build the Windows desktop application with a dark Cyber Cat visual system. *Done when:* a signed or test-packaged app opens and renders its main window.
36. [ ] **Three-mode selector.** Expose DPI only, DPI + VPN, and VPN only as clear selectable modes. *Done when:* UI state always reflects observed engine state, not just the requested mode.
37. [ ] **Independent engine controls.** Provide separate DPI and VPN status, start/stop, and error details. *Done when:* either engine can be operated without forcing the other to change.
38. [ ] **Connection status and recovery.** Show starting, running, degraded, stopping, and failed states with actionable recovery messages. *Done when:* UI transitions are driven by supervisor events.
39. [ ] **Profile and subscription screens.** Provide import, edit, select, update, and backup workflows. *Done when:* workflows use the persistent data layer and preserve existing profiles.
40. [ ] **Diagnostics and log export.** Provide bounded logs, useful error stages, TXT export, and secret redaction. *Done when:* exports contain diagnostic context but no credentials or private keys.
41. [ ] **Resource controls.** Add optional low-resource behavior, reduced animation, and bounded background polling. *Done when:* CPU/RAM behavior is measured and settings survive restart.
42. [ ] **Accessibility and localization.** Keyboard navigation, readable contrast, scalable UI, and Russian/English strings. *Done when:* main workflows pass keyboard and contrast checks.

## Phase 6 — Versioning, updates, and release channels (9 deliverables)

43. [ ] **Version scheme.** Adopt SemVer for product releases plus immutable build metadata and commit provenance. *Done when:* every build reports product version, build number, commit, and build time.
44. [ ] **Release channels.** Define Stable and Beta channels with independent release metadata. *Done when:* a user can select a channel and see its current version.
45. [ ] **Changelog format.** Maintain user-facing release notes grouped by features, fixes, compatibility, and breaking changes. *Done when:* every published release has a changelog.
46. [ ] **Update manifest.** Publish a signed or otherwise authenticated manifest containing version, channel, platform, artifact URL, and SHA-256. *Done when:* client rejects malformed or unauthenticated metadata.
47. [ ] **Update checker.** Check for updates on demand and optionally on a configurable schedule. *Done when:* no update is downloaded or installed without the configured user consent.
48. [ ] **Safe updater.** Download to a temporary location, verify authenticity and hash, stage the update, and switch only after validation. *Done when:* interrupted downloads leave the current installation usable.
49. [ ] **Data-preserving upgrade.** Upgrade application binaries without overwriting user profiles, subscriptions, rules, or logs. *Done when:* upgrade tests preserve all user data.
50. [ ] **Rollback.** Keep the previous known-good application version and restore it after a failed update or failed first launch. *Done when:* rollback is automatic only under defined failure conditions and is fully logged.
51. [ ] **Release artifacts and provenance.** Produce versioned x64 binaries, a portable ZIP, checksums, build metadata, and signed artifacts where signing is configured. *Done when:* the ZIP extracts and launches on clean Windows 10/11 x64, preserves its data directory across app replacement, and published files match CI artifacts and manifest hashes. See [PORTABLE.md](PORTABLE.md) for the package contract.

## Phase 7 — Installer and uninstaller (7 deliverables)

52. [ ] **Installer technology decision.** Compare MSIX, WiX/MSI, and a lightweight installer against driver, update, and per-user requirements. *Done when:* decision and limitations are recorded in an ADR.
53. [ ] **First-run installer.** Install application files, shortcuts, and required runtime components without silently changing network or driver state. *Done when:* clean Windows 10/11 x64 install succeeds.
54. [ ] **Upgrade installation.** Detect existing versions, close only KSZ-owned processes, preserve user data, and recover from interrupted installation. *Done when:* in-place upgrade tests pass.
55. [ ] **Uninstaller choices.** Offer remove-app-only and optional remove-user-data flows with clear warnings. *Done when:* default uninstall preserves user data and never removes unrelated Flowseal/WinDivert services or drivers.
56. [ ] **Dependency checks.** Check OS version, architecture, required runtimes, permissions, and available disk space. *Done when:* unsupported systems receive a clear explanation before installation.
57. [ ] **Code signing.** Sign installer and executable when a production certificate is available; verify signatures before update/install. *Done when:* Windows signature verification passes for release artifacts.
58. [ ] **Installer test matrix.** Test clean install, upgrade, downgrade prevention, uninstall, reinstall, low permissions, and interrupted setup. *Done when:* automated Windows VM tests pass.

## Phase 8 — Public portal and release operations (6 deliverables)

59. [ ] **KSZ portal foundation.** Publish a project landing page with purpose, supported OS, and project status. *Done when:* public HTTPS page is live and maintained.
60. [ ] **Downloads page.** Show Stable/Beta versions, architecture, release date, checksums, and installer links. *Done when:* download metadata is generated from the same release manifest as the updater.
61. [ ] **Release archive.** Keep previous supported versions with changelogs and checksums. *Done when:* archived artifacts remain verifiable and clearly marked unsupported where applicable.
62. [ ] **Documentation portal.** Publish installation, first-run, mode switching, profile import, troubleshooting, and recovery guides. *Done when:* docs match the shipped UI and are versioned.
63. [ ] **Known issues and service status.** Publish compatibility notes, known issues, and CI/release status. *Done when:* status is linked to real CI/release data rather than manually invented claims.
64. [ ] **Feedback and security contact.** Provide issue reporting, diagnostic bundle guidance, and a security disclosure route. *Done when:* users can report problems without being asked to publish secrets.

## Release gates

A release is not considered ready merely because Rust unit tests pass.

- **Gate A — Core preview:** Phases 1–2 complete; Windows adapters verified; no destructive behavior on foreign processes.
- **Gate B — Network beta:** Phase 3 complete; rollback, IPv4/IPv6, and real traffic tests pass on supported Windows versions.
- **Gate C — Public beta:** Phases 4–5 complete; persistent data, diagnostics, and three operating modes work end-to-end.
- **Gate D — Stable 1.0:** Phases 6–8 complete; signed installer/updater, rollback, portal, security review, and release test matrix pass.

## Current implementation snapshot

Implemented in the repository: Rust workspace, operating-mode model, adapter contract, transition supervisor with rollback tests, safe child-process launch primitive, conservative process ownership/stop policy, read-only Flowseal on-disk installation probe in `ksz-platform`, Windows query-only process identity inspection/revalidation (PID + OS creation time + canonical image path), a private kill-on-close Job Object for explicitly assigned KSZ-owned child handles, a native Win32 multi-screen preview shell (`ksz-desktop-ui`) with working five-section navigation and a diagnostics action to open the active log directory, a single-file session logger that truncates the previous log at startup, a sanitized core engine-event observer for start/health/stop/rollback with duration and state, a desktop logger sink that writes those events to `ksz.log`, diagnostic startup/error/panic-location events, ADR documentation, and Windows/Ubuntu CI workflow.

Not implemented yet: a production-ready GUI, engine mode controls, and a full interactive profile/subscription/settings workflow, live Flowseal/Mihomo adapter telemetry wired into the supervisor, network-stage diagnostic tracing, and in-app log export, Windows service inspection, executable file identity/signature verification, complete Job Object integration/child-tree tests, production Flowseal and Mihomo adapters, network transaction engine, profile/subscription UI, portable data persistence and upgrade verification, update system, installer, public portal, signed release packaging, and real traffic integration tests.

The roadmap is a plan, not a claim that the unchecked deliverables already exist. Update checkboxes only after code and validation evidence are present.
