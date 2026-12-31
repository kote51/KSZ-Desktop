use crate::{
    plan_transition, DesiredEngines, EngineAction, EngineAdapter, EngineEvent, EngineEventSink,
    EngineKind, EngineOperation, EngineSnapshot, OperatingMode,
};
use std::fmt;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionReport {
    pub requested_mode: OperatingMode,
    pub before: EngineSnapshot,
    pub after: EngineSnapshot,
    pub actions: Vec<EngineAction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorError {
    pub engine: EngineKind,
    pub operation: &'static str,
    pub reason: String,
    pub rollback_errors: Vec<String>,
}

impl fmt::Display for SupervisorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} {} failed: {}",
            self.engine, self.operation, self.reason
        )?;
        if !self.rollback_errors.is_empty() {
            write!(f, "; rollback errors: {}", self.rollback_errors.join("; "))?;
        }
        Ok(())
    }
}

impl std::error::Error for SupervisorError {}

/// Applies transitions in order: start, health-check, then stop obsolete engines.
/// The mutable receiver serializes transitions for a single supervisor owner.
pub struct EngineSupervisor<D, V> {
    dpi: D,
    vpn: V,
}

impl<D, V> EngineSupervisor<D, V>
where
    D: EngineAdapter,
    V: EngineAdapter,
    D::Error: fmt::Display,
    V::Error: fmt::Display,
{
    pub fn new(dpi: D, vpn: V) -> Self {
        Self { dpi, vpn }
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            dpi: self.dpi.state(),
            vpn: self.vpn.state(),
        }
    }

    pub fn apply_mode(&mut self, mode: OperatingMode) -> Result<TransitionReport, SupervisorError> {
        self.apply_mode_inner(mode, None)
    }

    pub fn apply_mode_with_observer(
        &mut self,
        mode: OperatingMode,
        observer: &mut dyn EngineEventSink,
    ) -> Result<TransitionReport, SupervisorError> {
        self.apply_mode_inner(mode, Some(observer))
    }

    fn apply_mode_inner(
        &mut self,
        mode: OperatingMode,
        mut observer: Option<&mut dyn EngineEventSink>,
    ) -> Result<TransitionReport, SupervisorError> {
        let before = self.snapshot();
        let actions = plan_transition(before, DesiredEngines::from(mode));
        let mut started = Vec::new();

        for action in actions.iter().copied() {
            let EngineAction::Start(kind) = action else {
                continue;
            };

            let started_at = Instant::now();
            if let Err(reason) = self.adapter_start(kind) {
                Self::record(
                    &mut observer,
                    kind,
                    EngineOperation::Start,
                    false,
                    self.engine_state(kind),
                    started_at.elapsed().as_millis() as u64,
                );
                let rollback_errors = self.rollback_started(&started, Some(kind), &mut observer);
                return Err(SupervisorError {
                    engine: kind,
                    operation: "start",
                    reason,
                    rollback_errors,
                });
            }
            Self::record(
                &mut observer,
                kind,
                EngineOperation::Start,
                true,
                self.engine_state(kind),
                started_at.elapsed().as_millis() as u64,
            );

            started.push(kind);
            let health_started_at = Instant::now();
            if let Err(reason) = self.adapter_health_check(kind) {
                Self::record(
                    &mut observer,
                    kind,
                    EngineOperation::HealthCheck,
                    false,
                    self.engine_state(kind),
                    health_started_at.elapsed().as_millis() as u64,
                );
                let rollback_errors = self.rollback_started(&started, None, &mut observer);
                return Err(SupervisorError {
                    engine: kind,
                    operation: "health_check",
                    reason,
                    rollback_errors,
                });
            }
            Self::record(
                &mut observer,
                kind,
                EngineOperation::HealthCheck,
                true,
                self.engine_state(kind),
                health_started_at.elapsed().as_millis() as u64,
            );
        }

        for action in actions.iter().copied() {
            let EngineAction::Stop(kind) = action else {
                continue;
            };
            let stopped_at = Instant::now();
            if let Err(reason) = self.adapter_stop(kind) {
                Self::record(
                    &mut observer,
                    kind,
                    EngineOperation::Stop,
                    false,
                    self.engine_state(kind),
                    stopped_at.elapsed().as_millis() as u64,
                );
                return Err(SupervisorError {
                    engine: kind,
                    operation: "stop",
                    reason,
                    rollback_errors: Vec::new(),
                });
            }
            Self::record(
                &mut observer,
                kind,
                EngineOperation::Stop,
                true,
                self.engine_state(kind),
                stopped_at.elapsed().as_millis() as u64,
            );
        }

        Ok(TransitionReport {
            requested_mode: mode,
            before,
            after: self.snapshot(),
            actions,
        })
    }

    fn engine_state(&self, kind: EngineKind) -> crate::EngineState {
        match kind {
            EngineKind::FlowsealDpi => self.dpi.state(),
            EngineKind::MihomoVpn => self.vpn.state(),
        }
    }

    fn record(
        observer: &mut Option<&mut dyn EngineEventSink>,
        engine: EngineKind,
        operation: EngineOperation,
        success: bool,
        state: crate::EngineState,
        duration_ms: u64,
    ) {
        if let Some(sink) = observer.as_mut() {
            (**sink).record(EngineEvent {
                engine,
                operation,
                success,
                state,
                duration_ms,
            });
        }
    }

    fn adapter_start(&mut self, kind: EngineKind) -> Result<(), String> {
        match kind {
            EngineKind::FlowsealDpi => self.dpi.start().map_err(|e| e.to_string()),
            EngineKind::MihomoVpn => self.vpn.start().map_err(|e| e.to_string()),
        }
    }

    fn adapter_stop(&mut self, kind: EngineKind) -> Result<(), String> {
        match kind {
            EngineKind::FlowsealDpi => self.dpi.stop().map_err(|e| e.to_string()),
            EngineKind::MihomoVpn => self.vpn.stop().map_err(|e| e.to_string()),
        }
    }

    fn adapter_health_check(&mut self, kind: EngineKind) -> Result<(), String> {
        match kind {
            EngineKind::FlowsealDpi => self.dpi.health_check().map_err(|e| e.to_string()),
            EngineKind::MihomoVpn => self.vpn.health_check().map_err(|e| e.to_string()),
        }
    }

    fn rollback_started(
        &mut self,
        started: &[EngineKind],
        also_stop: Option<EngineKind>,
        observer: &mut Option<&mut dyn EngineEventSink>,
    ) -> Vec<String> {
        let mut errors = Vec::new();
        if let Some(kind) = also_stop {
            let stopped_at = Instant::now();
            let result = self.adapter_stop(kind);
            Self::record(
                observer,
                kind,
                EngineOperation::RollbackStop,
                result.is_ok(),
                self.engine_state(kind),
                stopped_at.elapsed().as_millis() as u64,
            );
            if let Err(reason) = result {
                errors.push(format!("{kind:?}: {reason}"));
            }
        }
        for kind in started.iter().rev().copied() {
            let stopped_at = Instant::now();
            let result = self.adapter_stop(kind);
            Self::record(
                observer,
                kind,
                EngineOperation::RollbackStop,
                result.is_ok(),
                self.engine_state(kind),
                stopped_at.elapsed().as_millis() as u64,
            );
            if let Err(reason) = result {
                errors.push(format!("{kind:?}: {reason}"));
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EngineState;

    #[derive(Debug)]
    struct FakeEngine {
        kind: EngineKind,
        state: EngineState,
        fail_start: bool,
        fail_health: bool,
        fail_stop: bool,
    }

    impl FakeEngine {
        fn new(kind: EngineKind, state: EngineState) -> Self {
            Self {
                kind,
                state,
                fail_start: false,
                fail_health: false,
                fail_stop: false,
            }
        }
    }

    impl EngineAdapter for FakeEngine {
        type Error = &'static str;

        fn kind(&self) -> EngineKind {
            self.kind
        }

        fn state(&self) -> EngineState {
            self.state
        }

        fn start(&mut self) -> Result<(), Self::Error> {
            if self.fail_start {
                return Err("start rejected");
            }
            self.state = EngineState::Running;
            Ok(())
        }

        fn stop(&mut self) -> Result<(), Self::Error> {
            if self.fail_stop {
                return Err("stop rejected");
            }
            self.state = EngineState::Stopped;
            Ok(())
        }

        fn health_check(&mut self) -> Result<(), Self::Error> {
            if self.fail_health {
                return Err("health check failed");
            }
            Ok(())
        }
    }

    fn supervisor(dpi: FakeEngine, vpn: FakeEngine) -> EngineSupervisor<FakeEngine, FakeEngine> {
        EngineSupervisor::new(dpi, vpn)
    }

    #[test]
    fn starts_and_checks_replacements_before_stopping_old_engine() {
        let dpi = FakeEngine::new(EngineKind::FlowsealDpi, EngineState::Running);
        let vpn = FakeEngine::new(EngineKind::MihomoVpn, EngineState::Stopped);
        let mut supervisor = supervisor(dpi, vpn);

        let report = supervisor.apply_mode(OperatingMode::VpnOnly).unwrap();

        assert_eq!(report.before.dpi, EngineState::Running);
        assert_eq!(report.after.dpi, EngineState::Stopped);
        assert_eq!(report.after.vpn, EngineState::Running);
    }

    #[test]
    fn failed_start_does_not_stop_existing_engine() {
        let dpi = FakeEngine::new(EngineKind::FlowsealDpi, EngineState::Running);
        let mut vpn = FakeEngine::new(EngineKind::MihomoVpn, EngineState::Stopped);
        vpn.fail_start = true;
        let mut supervisor = supervisor(dpi, vpn);

        let error = supervisor.apply_mode(OperatingMode::VpnOnly).unwrap_err();

        assert_eq!(error.operation, "start");
        assert_eq!(supervisor.snapshot().dpi, EngineState::Running);
        assert_eq!(supervisor.snapshot().vpn, EngineState::Stopped);
    }

    #[test]
    fn failed_health_check_rolls_back_new_engine_and_keeps_old_engine() {
        let dpi = FakeEngine::new(EngineKind::FlowsealDpi, EngineState::Running);
        let mut vpn = FakeEngine::new(EngineKind::MihomoVpn, EngineState::Stopped);
        vpn.fail_health = true;
        let mut supervisor = supervisor(dpi, vpn);

        let error = supervisor.apply_mode(OperatingMode::VpnOnly).unwrap_err();

        assert_eq!(error.operation, "health_check");
        assert_eq!(supervisor.snapshot().dpi, EngineState::Running);
        assert_eq!(supervisor.snapshot().vpn, EngineState::Stopped);
    }

    #[derive(Default)]
    struct EventCollector(Vec<crate::EngineEvent>);

    impl crate::EngineEventSink for EventCollector {
        fn record(&mut self, event: crate::EngineEvent) {
            self.0.push(event);
        }
    }

    #[test]
    fn observer_receives_start_health_and_stop_events_in_order() {
        let dpi = FakeEngine::new(EngineKind::FlowsealDpi, EngineState::Running);
        let vpn = FakeEngine::new(EngineKind::MihomoVpn, EngineState::Stopped);
        let mut supervisor = supervisor(dpi, vpn);
        let mut events = EventCollector::default();

        supervisor
            .apply_mode_with_observer(OperatingMode::VpnOnly, &mut events)
            .unwrap();

        assert_eq!(
            events
                .0
                .iter()
                .map(|event| event.operation)
                .collect::<Vec<_>>(),
            vec![
                crate::EngineOperation::Start,
                crate::EngineOperation::HealthCheck,
                crate::EngineOperation::Stop,
            ]
        );
        assert!(events.0.iter().all(|event| event.success));
        assert_eq!(events.0[0].engine, EngineKind::MihomoVpn);
        assert_eq!(events.0[2].engine, EngineKind::FlowsealDpi);
    }

    #[test]
    fn observer_receives_failed_health_check_and_rollback_without_error_text() {
        let dpi = FakeEngine::new(EngineKind::FlowsealDpi, EngineState::Running);
        let mut vpn = FakeEngine::new(EngineKind::MihomoVpn, EngineState::Stopped);
        vpn.fail_health = true;
        let mut supervisor = supervisor(dpi, vpn);
        let mut events = EventCollector::default();

        assert!(supervisor
            .apply_mode_with_observer(OperatingMode::VpnOnly, &mut events)
            .is_err());

        assert_eq!(events.0.len(), 3);
        assert_eq!(events.0[1].operation, crate::EngineOperation::HealthCheck);
        assert!(!events.0[1].success);
        assert_eq!(events.0[2].operation, crate::EngineOperation::RollbackStop);
        assert!(events.0[2].success);
    }
}
