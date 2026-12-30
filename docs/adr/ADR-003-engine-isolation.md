# ADR-003: Keep DPI and VPN engines independent

- Status: Accepted
- Decision: Flowseal DPI and VPN backends remain independent engines coordinated by KSZ.
- Rationale: preserve upstream compatibility and allow either engine to run alone or together.
- Consequence: no direct coupling of engine internals; integration occurs through verified process and control interfaces.
