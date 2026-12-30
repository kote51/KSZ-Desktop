//! KSZ Desktop orchestration primitives.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingMode { DpiOnly, DpiAndVpn, VpnOnly }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState { Stopped, Starting, Running, Degraded, Stopping, Failed }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind { FlowsealDpi, MihomoVpn }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesiredEngines { pub dpi: bool, pub vpn: bool }

impl From<OperatingMode> for DesiredEngines {
    fn from(mode: OperatingMode) -> Self {
        match mode {
            OperatingMode::DpiOnly => Self { dpi: true, vpn: false },
            OperatingMode::DpiAndVpn => Self { dpi: true, vpn: true },
            OperatingMode::VpnOnly => Self { dpi: false, vpn: true },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dpi_only_selects_only_dpi() { assert_eq!(DesiredEngines::from(OperatingMode::DpiOnly), DesiredEngines { dpi: true, vpn: false }); }
    #[test] fn combined_mode_selects_both() { assert_eq!(DesiredEngines::from(OperatingMode::DpiAndVpn), DesiredEngines { dpi: true, vpn: true }); }
    #[test] fn vpn_only_selects_only_vpn() { assert_eq!(DesiredEngines::from(OperatingMode::VpnOnly), DesiredEngines { dpi: false, vpn: true }); }
}
