# KSZ Desktop

A Windows 10/11 x64 desktop controller for independent DPI and VPN engines.

## Operating modes

- DPI only (Flowseal)
- DPI + VPN
- VPN only

## Architecture

KSZ Desktop uses a Rust orchestration core. Flowseal remains an independent DPI engine; Mihomo Core is the first planned native VPN backend, with adapters for compatible third-party clients.

User profiles, subscriptions, routing preferences, and geodata must be preserved across mode changes. Network changes must be transactional and reversible. Secrets must never be written to diagnostic logs.

See `docs/` for architecture decisions and roadmap.