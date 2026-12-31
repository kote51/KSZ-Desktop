# KSZ Desktop

A Windows 10/11 x64 desktop controller for independent DPI and VPN engines.

> **Development status:** engineering scaffold. This repository does not yet contain a production desktop GUI, production Flowseal/Mihomo adapters, installer, in-app updater, or public download portal.

## Planned operating modes

- **DPI only** — Flowseal DPI engine.
- **DPI + VPN** — independent Flowseal and VPN engines running together.
- **VPN only** — VPN engine without Flowseal.

Mihomo Core is the first planned native VPN backend. Third-party clients will be supported only through verified API, IPC, named-pipe, or CLI adapters.

## Implemented foundation

- Rust workspace and typed operating-mode model.
- Engine adapter contract and transition supervisor with rollback tests.
- Safe child-process launch primitive.
- Conservative process ownership and stop authorization policy.
- Windows and Ubuntu CI for formatting, tests, and Clippy.
- Architecture, security rules, and numbered ADRs.

These are foundation components, not a finished user-facing application.

## Roadmap

The product roadmap contains **64 deliverables across 8 phases**, each with a completion criterion:

1. Core and engineering foundation.
2. Windows engine adapters.
3. Network safety and Flowseal/Mihomo coexistence.
4. Profiles, imports, and data durability.
5. Desktop application and diagnostics.
6. Versioning, update channels, and rollback.
7. Installer and uninstaller.
8. Public portal and release operations.

See [docs/ROADMAP.md](docs/ROADMAP.md) for statuses, descriptions, acceptance criteria, and release gates. The first test distribution is planned as a ZIP portable package; its data and safety contract is documented in [docs/PORTABLE.md](docs/PORTABLE.md).

## Safety principles

- DPI and VPN remain independent engines.
- A process name match does not grant permission to stop a process.
- Routine mode switching must not remove Flowseal/WinDivert services or drivers.
- User profiles and subscriptions must survive application upgrades.
- Network changes must be validated and reversible.
- Credentials, subscription URLs, and private keys must not appear in logs.

## Current release state

There is no production release, installer, update service, or public portal yet. CI success verifies the Rust foundation only; it does not prove real network operation.
