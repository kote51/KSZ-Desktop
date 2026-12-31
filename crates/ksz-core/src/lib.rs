//! KSZ Desktop orchestration primitives.
//!
//! This crate deliberately contains policy and contracts only. Platform-specific
//! process and network operations belong in backend adapters.

pub mod supervisor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineOperation {
    Start,
    HealthCheck,
    Stop,
    RollbackStop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineEvent {
    pub engine: EngineKind,
    pub operation: EngineOperation,
    pub success: bool,
    pub state: EngineState,
    pub duration_ms: u64,
}

/// Receives sanitized lifecycle events. Implementations must not log raw configs,
/// credentials, command lines, or adapter error strings.
pub trait EngineEventSink {
    fn record(&mut self, event: EngineEvent);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingMode {
    DpiOnly,
    DpiAndVpn,
    VpnOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    Stopped,
    Starting,
    Running,
    Degraded,
    Stopping,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    FlowsealDpi,
    MihomoVpn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesiredEngines {
    pub dpi: bool,
    pub vpn: bool,
}

impl From<OperatingMode> for DesiredEngines {
    fn from(mode: OperatingMode) -> Self {
        match mode {
            OperatingMode::DpiOnly => Self {
                dpi: true,
                vpn: false,
            },
            OperatingMode::DpiAndVpn => Self {
                dpi: true,
                vpn: true,
            },
            OperatingMode::VpnOnly => Self {
                dpi: false,
                vpn: true,
            },
        }
    }
}

/// An action in a mode transition. Starts are planned before stops so that
/// a replacement engine can be brought up before the current engine is removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineAction {
    Start(EngineKind),
    Stop(EngineKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineSnapshot {
    pub dpi: EngineState,
    pub vpn: EngineState,
}

impl EngineSnapshot {
    pub const fn stopped() -> Self {
        Self {
            dpi: EngineState::Stopped,
            vpn: EngineState::Stopped,
        }
    }
}

/// Produce a deterministic transition plan without performing system changes.
/// Running and degraded engines count as present; the supervisor must health-check
/// degraded engines before declaring the requested mode ready.
pub fn plan_transition(current: EngineSnapshot, desired: DesiredEngines) -> Vec<EngineAction> {
    let mut actions = Vec::with_capacity(2);
    let dpi_present = matches!(current.dpi, EngineState::Running | EngineState::Degraded);
    let vpn_present = matches!(current.vpn, EngineState::Running | EngineState::Degraded);

    if desired.dpi && !dpi_present {
        actions.push(EngineAction::Start(EngineKind::FlowsealDpi));
    }
    if desired.vpn && !vpn_present {
        actions.push(EngineAction::Start(EngineKind::MihomoVpn));
    }
    if !desired.dpi && current.dpi != EngineState::Stopped {
        actions.push(EngineAction::Stop(EngineKind::FlowsealDpi));
    }
    if !desired.vpn && current.vpn != EngineState::Stopped {
        actions.push(EngineAction::Stop(EngineKind::MihomoVpn));
    }
    actions
}

/// Contract implemented by each concrete engine backend.
/// Implementations must use bounded operations and must not mutate unrelated
/// user configuration or persistent Windows networking state.
pub trait EngineAdapter {
    type Error;

    fn kind(&self) -> EngineKind;
    fn state(&self) -> EngineState;
    fn start(&mut self) -> Result<(), Self::Error>;
    fn stop(&mut self) -> Result<(), Self::Error>;
    fn health_check(&mut self) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_map_to_expected_engines() {
        assert_eq!(
            DesiredEngines::from(OperatingMode::DpiOnly),
            DesiredEngines {
                dpi: true,
                vpn: false
            }
        );
        assert_eq!(
            DesiredEngines::from(OperatingMode::DpiAndVpn),
            DesiredEngines {
                dpi: true,
                vpn: true
            }
        );
        assert_eq!(
            DesiredEngines::from(OperatingMode::VpnOnly),
            DesiredEngines {
                dpi: false,
                vpn: true
            }
        );
    }

    #[test]
    fn stopped_to_combined_starts_both_without_stopping() {
        assert_eq!(
            plan_transition(
                EngineSnapshot::stopped(),
                DesiredEngines::from(OperatingMode::DpiAndVpn)
            ),
            vec![
                EngineAction::Start(EngineKind::FlowsealDpi),
                EngineAction::Start(EngineKind::MihomoVpn)
            ]
        );
    }

    #[test]
    fn dpi_to_vpn_starts_replacement_before_stopping_current() {
        let current = EngineSnapshot {
            dpi: EngineState::Running,
            vpn: EngineState::Stopped,
        };
        assert_eq!(
            plan_transition(current, DesiredEngines::from(OperatingMode::VpnOnly)),
            vec![
                EngineAction::Start(EngineKind::MihomoVpn),
                EngineAction::Stop(EngineKind::FlowsealDpi)
            ]
        );
    }

    #[test]
    fn combined_to_dpi_stops_only_vpn() {
        let current = EngineSnapshot {
            dpi: EngineState::Running,
            vpn: EngineState::Running,
        };
        assert_eq!(
            plan_transition(current, DesiredEngines::from(OperatingMode::DpiOnly)),
            vec![EngineAction::Stop(EngineKind::MihomoVpn)]
        );
    }

    #[test]
    fn degraded_engine_is_not_started_twice() {
        let current = EngineSnapshot {
            dpi: EngineState::Degraded,
            vpn: EngineState::Stopped,
        };
        assert_eq!(
            plan_transition(current, DesiredEngines::from(OperatingMode::DpiOnly)),
            Vec::<EngineAction>::new()
        );
    }

    #[test]
    fn failed_engine_is_scheduled_for_start_when_desired() {
        let current = EngineSnapshot {
            dpi: EngineState::Failed,
            vpn: EngineState::Stopped,
        };
        assert_eq!(
            plan_transition(current, DesiredEngines::from(OperatingMode::DpiOnly)),
            vec![EngineAction::Start(EngineKind::FlowsealDpi)]
        );
    }

    #[test]
    fn stopping_engine_is_scheduled_for_stop_when_not_desired() {
        let current = EngineSnapshot {
            dpi: EngineState::Stopped,
            vpn: EngineState::Stopping,
        };
        assert_eq!(
            plan_transition(current, DesiredEngines::from(OperatingMode::DpiOnly)),
            vec![
                EngineAction::Start(EngineKind::FlowsealDpi),
                EngineAction::Stop(EngineKind::MihomoVpn)
            ]
        );
    }

    #[test]
    fn already_matching_mode_has_no_actions() {
        let current = EngineSnapshot {
            dpi: EngineState::Running,
            vpn: EngineState::Running,
        };
        assert!(
            plan_transition(current, DesiredEngines::from(OperatingMode::DpiAndVpn)).is_empty()
        );
    }
}
