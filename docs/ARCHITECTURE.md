# Architecture

KSZ Desktop is a Windows 10/11 x64 control plane with a Rust orchestration core. DPI and VPN engines remain independent components; the UI coordinates them without merging their implementations.

## Components
- UI: dark Cyber Cat desktop experience.
- Rust Core: typed operating modes, lifecycle coordination, and policy decisions.
- Platform Probe (`ksz-platform`): read-only Flowseal installation discovery. It reports executable and optional WinDivert files on disk; it does not inspect services/processes or change the system.
- Engine Supervisor: process ownership policy, health checks, bounded shutdown, and restart policy. Windows process identity and Job Object containment are still pending.
- DPI adapter: Flowseal-compatible launch/status/stop integration; preserve strategy files and hostlists.
- VPN adapter: Mihomo Core as the first native backend, controlled through its authenticated external-controller API or supported IPC.
- Network Guard: snapshot, validate, apply, verify, and rollback network changes.
- Diagnostics: structured logs with secret and credential redaction.

## Operating modes
1. DPI only: Flowseal enabled; VPN disabled.
2. DPI + VPN: both independent engines enabled.
3. VPN only: VPN enabled; Flowseal disabled.

Mode changes must be transactional. Prevent duplicate Flowseal or Mihomo instances. Never delete driver services or rewrite user strategies as routine mode-switch behavior. The current repository is an engineering scaffold: the Flowseal probe is read-only and production engine adapters are not implemented yet.

## VPN provider contract
The provider contract includes detect, start, stop, health, connect, disconnect, get_status, and get_logs. Third-party GUI clients are supported only through explicit adapters for verified APIs, named pipes, IPC, or CLI contracts; no universal compatibility is assumed.

## Configuration and data
Subscriptions, profiles, routing preferences, and geodata are user data, separate from binaries. Imports are versioned and backed up. Unknown formats must fail safely rather than silently dropping fields.
