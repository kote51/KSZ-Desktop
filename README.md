# KSZ Desktop

A Windows 10/11 x64 desktop controller for independent DPI and VPN engines.

> **Development status:** early preview shell. A native Windows window now exists in source, but it is not yet a packaged portable release and does not start or stop network engines. Production Flowseal/Mihomo adapters, installer, updater, and public download portal are not available.

## Planned operating modes

- **DPI only** — Flowseal DPI engine.
- **DPI + VPN** — independent Flowseal and VPN engines running together.
- **VPN only** — VPN engine without Flowseal.

Mihomo Core is the first planned native VPN backend. Third-party clients will be supported only through verified API, IPC, named-pipe, or CLI adapters.

## Implemented foundation

- Rust workspace and typed operating-mode model.
- Engine adapter contract and transition supervisor with rollback tests.
- Safe child-process launch primitive and conservative process ownership policy.
- Read-only Flowseal installation probe and Windows process identity inspection.
- Initial Win32 preview window showing the three planned modes and explicit unavailable-engine status.
- Windows and Ubuntu CI for formatting, tests, and Clippy.

The preview window is informational only: mode rows are not operational controls, and it makes no network or process changes.

## Roadmap

The product roadmap contains **64 deliverables across 8 phases**, each with a completion criterion. See [docs/ROADMAP.md](docs/ROADMAP.md) for statuses and [docs/PORTABLE.md](docs/PORTABLE.md) for the first ZIP package contract.

## Safety principles

- DPI and VPN remain independent engines.
- A process name match does not grant permission to stop a process.
- Routine mode switching must not remove Flowseal/WinDivert services or drivers.
- User profiles and subscriptions must survive application upgrades.
- Network changes must be validated and reversible.
- Credentials, subscription URLs, and private keys must not appear in logs.

## Current release state

No portable ZIP, production release, installer, update service, or public portal exists yet. CI success verifies source compilation and tests; it does not prove real network operation.
