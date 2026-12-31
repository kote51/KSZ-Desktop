# Engine adapter contract

The Rust core defines policy and a platform-neutral adapter contract. Concrete Windows process, service, and controller operations are implemented in separate adapters.

## Required behavior

Each adapter reports its engine kind and observed lifecycle state, supports bounded start/stop operations, and exposes a health check. An adapter must not silently rewrite user profiles, strategy files, geodata, DNS, routes, proxy settings, firewall rules, or Windows services outside its explicitly requested operation.

## Transition policy

The core computes a deterministic plan. Required engines are started before no-longer-required engines are stopped, allowing the replacement to be validated first. A degraded engine is treated as present to prevent duplicate process launches; it must be health-checked and surfaced as degraded. Failed and transitional states require adapter-specific reconciliation before the mode can be reported ready.

## Failure handling — implementation requirement

The runtime supervisor must execute each operation with a timeout, record the observed state after each step, and stop the transition on the first failure. If a newly started engine fails health validation, it must be stopped and the previous engine set retained. A mode is not reported active until all desired engines pass health checks and undesired engines are confirmed stopped.

## Backend boundaries

- Flowseal adapter: detect existing installation and distinguish service-owned from standalone process instances. Never remove WinDivert services/drivers as a routine mode switch.
- Mihomo adapter: own or attach to a verified Mihomo Core instance, use an authenticated local controller, and keep controller secrets out of logs and command-line arguments where possible.
- Third-party GUI adapters: allowed only after their actual IPC/API/CLI contract is verified.


## Current platform probe

The `ksz-platform` crate currently provides a read-only Flowseal filesystem probe. It can identify a supported `winws2.exe` layout and report optional WinDivert files and conventional data directories. It does not determine whether a driver or service is installed/running, enumerate processes, establish process ownership, or start/stop Flowseal. File presence is not treated as proof of service state or process ownership.

The probe performs no writes and does not change strategies, hostlists, services, drivers, routes, DNS, or proxy settings. Its tests use temporary directories and verify that existing user data remains untouched.
