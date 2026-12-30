# ADR-002: Single owner for KSZ-managed transitions

- Status: Accepted
- Decision: One orchestrator owns KSZ-initiated mode transitions and serializes them.
- Rationale: concurrent starts/stops and overlapping route changes can produce inconsistent network state.
- Consequence: adapters report state and perform bounded operations; they do not independently initiate competing KSZ mode transitions.
