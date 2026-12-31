# KSZ Desktop

A Windows 10/11 x64 desktop controller for independent DPI and VPN engines.

> **Development status:** interactive preview shell. The native Windows window now has working section navigation for Overview, Profiles, Subscriptions, Diagnostics, and Settings. The Diagnostics screen can open the active log directory. The preview still does not start or stop network engines, import configurations, or change Windows network state.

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
- Native Win32 preview with functional navigation across five sections.
- Diagnostics screen with a working action to open the single-file log directory.
- Session logger truncates the previous log at startup; diagnostic engine-event sink is ready for supervisor integration.
- Windows and Ubuntu CI for formatting, tests, and Clippy.

The preview's mode cards and profile/subscription/settings descriptions are informational. Engine adapters, persistent profile storage, subscription parsers, and actual mode controls are not yet connected.

## Roadmap

The product roadmap contains **64 deliverables across 8 phases**, each with a completion criterion. See [docs/ROADMAP.md](docs/ROADMAP.md) for statuses and [docs/PORTABLE.md](docs/PORTABLE.md) for the ZIP package contract.

## Safety principles

- DPI and VPN remain independent engines.
- A process name match does not grant permission to stop a process.
- Routine mode switching must not remove Flowseal/WinDivert services or drivers.
- User profiles and subscriptions must survive application upgrades.
- Network changes must be validated and reversible.
- Credentials, subscription URLs, and private keys must not appear in logs.

## Current release state

A Windows x64 preview ZIP is produced by CI. It is not a production VPN client, installer, updater, or public release. CI success verifies source compilation and packaging, not real network operation or interactive desktop usability on every supported Windows system.
