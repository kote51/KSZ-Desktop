# ADR-006: Universal VPN backend

- Status: Accepted
- Decision: Do not bind KSZ Desktop to one VPN GUI. Mihomo Core is the first native backend; other clients are integrated through explicit adapters when they expose a verifiable API, named pipe, IPC, or CLI contract.
- Rationale: users should be able to choose a compatible VPN engine/client without making the KSZ UI dependent on a particular shell.
- Provider contract: detect, start, stop, health, connect, disconnect, get_status, and get_logs.
- Data policy: subscriptions and profiles are managed independently of binaries; imports are versioned and backed up; unknown formats fail safely; secrets are redacted from logs.
- Validation: verify Flowseal WinDivert and VPN TUN coexistence, endpoint bypass, DNS, IPv4/IPv6, system proxy interactions, duplicate-process prevention, and recovery. No compatibility claim is made for clients without a tested adapter.
