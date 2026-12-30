# ADR-004: Strict Flowseal compatibility

- Status: Accepted
- Decision: Integrate with the user's existing Flowseal distribution and strategy files without rewriting or deleting them.
- Rationale: preserve working geodomains, hostlists, Lua scripts, and launch parameters.
- Consequence: support detection and controlled launch/stop first; service removal and driver cleanup are never routine mode-switch actions.
