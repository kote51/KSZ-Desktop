# Roadmap

## Phase 0 — Repository and contracts
- [x] Initialize Rust workspace and mode model.
- [x] Record architecture and safety constraints.
- [ ] Add CI verification and Windows build baseline.

## Phase 1 — Engine supervision
- [ ] Define adapter traits and lifecycle state machine.
- [ ] Implement Flowseal detection and safe process/service ownership.
- [ ] Implement Mihomo process lifecycle and authenticated controller client.
- [ ] Add crash recovery and duplicate-process prevention.

## Phase 2 — Network safety
- [ ] Snapshot routes, DNS, proxy and relevant interface state.
- [ ] Add endpoint bypass and DNS/IPv4/IPv6 validation.
- [ ] Implement transactional apply/verify/rollback.
- [ ] Test Flowseal WinDivert + Mihomo TUN coexistence on Windows.

## Phase 3 — Desktop UI
- [ ] Dark Cyber Cat UI and three operating modes.
- [ ] Profile/subscription management with backups.
- [ ] Unified diagnostics and export with secret redaction.

## Phase 4 — Release readiness
- [ ] Windows 10/11 x64 integration tests.
- [ ] Real traffic tests for each mode and transitions.
- [ ] Signed release packaging and upgrade/rollback tests.
