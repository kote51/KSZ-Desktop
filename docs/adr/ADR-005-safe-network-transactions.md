# ADR-005: Safe network transactions

- Status: Accepted
- Decision: Treat DNS, route, proxy, and interface changes as reversible transactions.
- Rationale: a failed VPN or DPI transition must not strand the host without connectivity.
- Consequence: capture baseline state, apply minimal changes, verify, and rollback on failure. Ask before destructive or persistent system changes.
