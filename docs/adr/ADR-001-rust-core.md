# ADR-001: Rust orchestration core

- Status: Accepted
- Decision: Use Rust for the desktop control plane, lifecycle orchestration, and network transaction logic.
- Rationale: explicit state modeling, memory safety, and a suitable Windows systems integration ecosystem.
- Consequence: engine-specific functionality remains behind adapters; Rust is not a reason to rewrite Flowseal or Mihomo.
