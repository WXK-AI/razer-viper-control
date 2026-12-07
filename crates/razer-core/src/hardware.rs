use crate::device::DeviceDescriptor;
use crate::models::{
    CapabilityResult, DeviceState, HardwareWheelSettings, MouseProfile, ScrollWheelMode,
    WheelHardwareCapability,
};
use crate::protocol::{RazerReport, RazerReportError, RazerReportStatus};
use crate::validation::RazerValidationError;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareApplyReason {
    ExplicitApply,
    ProfileSelection,
    DpiCycle,
    Reconnect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareProfileSettings {
    pub dpi_stages: Vec<u16>,
    pub dpi_stages_y: Vec<u16>,
    pub active_stage: usize,
    pub polling_rate_hz: u16,
    pub wheel: HardwareWheelSettings,
}

impl From<&MouseProfile> for HardwareProfileSettings {
    fn from(p: &MouseProfile) -> Self {
        Self {
            dpi_stages: p.dpi_stages.clone(),
            dpi_stages_y: p.resolved_dpi_stages_y(),
            active_stage: p.active_stage,
            polling_rate_hz: p.polling_rate_hz,
            wheel: p.wheel_settings.hardware.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HardwareApplyPlan {
    pub set_dpi_stages: bool,
    pub set_dpi: bool,
    pub set_polling: bool,
    pub set_scroll_mode: bool,
    pub set_acceleration: bool,
    pub set_smart_reel: bool,
}

impl HardwareApplyPlan {
    pub const fn is_empty(&self) -> bool {
        !(self.set_dpi_stages
            || self.set_dpi
            || self.set_polling
            || self.set_scroll_mode
            || self.set_acceleration
            || self.set_smart_reel)
    }

    pub fn command_count(&self) -> usize {
        usize::from(self.set_dpi_stages)
            + usize::from(self.set_dpi)
            + usize::from(self.set_polling)
            + usize::from(self.set_scroll_mode)
            + usize::from(self.set_acceleration)
            + usize::from(self.set_smart_reel)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareApplyField {
    DpiStages,
    Dpi,
    PollingRate,
    ScrollMode,
    Acceleration,
    SmartReel,
}

impl HardwareApplyField {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::DpiStages => "DPI stages",
            Self::Dpi => "DPI",
            Self::PollingRate => "polling rate",
            Self::ScrollMode => "scroll mode",
            Self::Acceleration => "scroll acceleration",
            Self::SmartReel => "smart reel",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HardwareApplyResult {
    Verified,
    Unverified { mismatches: Vec<HardwareApplyField> },
    Superseded,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RazerCommandError {
    #[error("Device is disconnected.")]
    Disconnected,
    #[error("HID transport error: {0}")]
    Transport(String),
    #[error("Device reported busy after max retries.")]
    BusyTimeout,
    #[error("Command unsupported by firmware.")]
    NotSupported,
    #[error("Device returned failure status {0:#04x}.")]
    DeviceFailure(u8),
    #[error(transparent)]
    Report(#[from] RazerReportError),
    #[error(transparent)]
    Validation(#[from] RazerValidationError),
    #[error("Unknown wheel readback for requested fields.")]
    UnknownWheelReadback,
}

impl RazerCommandError {
    pub const fn should_invalidate_session(&self) -> bool {
        matches!(self, Self::Disconnected | Self::Transport(_) | Self::BusyTimeout)
    }
}

pub trait RazerTransport: Send + Sync {
    fn is_connected(&self) -> bool;
    fn send_and_receive(&self, request: RazerReport) -> Result<RazerReport, RazerCommandError>;
}

/// Deterministic in-memory mock device modeling Razer Viper V3 HyperSpeed registers.
#[derive(Debug)]
pub struct MockViperDevice {
    pub connected: bool,
    pub battery_percent: u8,
    pub is_charging: bool,
    pub dpi_x: u16,
    pub dpi_y: u16,
    pub dpi_stages: Vec<(u16, u16)>,
    pub active_stage: usize,
    pub polling_rate_hz: u16,
    pub scroll_mode: ScrollWheelMode,
    pub scroll_accel: bool,
    pub smart_reel: bool,
    pub busy_responses_remaining: usize,
    pub wheel_supported: bool,
    pub command_log: Vec<(u8, u8)>,
}

impl Default for MockViperDevice {
    fn default() -> Self {
        Self {
            connected: true,
            battery_percent: 84,
            is_charging: false,
            dpi_x: 1600,
            dpi_y: 1600,
            dpi_stages: vec![(800, 800), (1600, 1600), (3200, 3200)],
            active_stage: 2,
            polling_rate_hz: 1000,
            scroll_mode: ScrollWheelMode::Tactile,
            scroll_accel: false,
            smart_reel: false,
            busy_responses_remaining: 0,
            wheel_supported: false, // Viper V3 HyperSpeed has no motorized SmartReel hardware
            command_log: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct MockTransport {
    pub state: Arc<Mutex<MockViperDevice>>,
}

impl Default for MockTransport {
    fn default() -> Self {
        Self::new(MockViperDevice::default())
    }
}

impl MockTransport {
    pub fn new(device: MockViperDevice) -> Self {
        Self {
            state: Arc::new(Mutex::new(device)),
        }
    }
}

impl RazerTransport for MockTransport {
    fn is_connected(&self) -> bool {
        self.state.lock().map(|s| s.connected).unwrap_or(false)
    }

    fn send_and_receive(&self, request: RazerReport) -> Result<RazerReport, RazerCommandError> {
        let mut dev = self
            .state
            .lock()
            .map_err(|_| RazerCommandError::Transport("mutex poisoned".into()))?;
        if !dev.connected {
            return Err(RazerCommandError::Disconnected);
        }
        dev.command_log.push((request.command_class, request.command_id));
        if dev.busy_responses_remaining > 0 {
            dev.busy_responses_remaining -= 1;
            let mut resp = request;
            resp.status = RazerReportStatus::Busy as u8;
            resp.refresh_crc();
            return Ok(resp);
        }

        let mut resp = request;
        resp.status = RazerReportStatus::Successful as u8;

        match (request.command_class, request.command_id) {
            (0x07, 0x80) => {
                resp.arguments[1] = ((dev.battery_percent as u16 * 255 + 99) / 100).min(255) as u8;
            }
            (0x07, 0x84) => {
                resp.arguments[1] = u8::from(dev.is_charging);
            }
            (0x00, 0x85) => {
                resp.arguments[0] = match dev.polling_rate_hz {
                    1000 => 0x01,
                    500 => 0x02,
                    125 => 0x08,
                    _ => 0x01,
                };
            }
            (0x00, 0x05) => {
                dev.polling_rate_hz = match request.arguments[0] {
                    0x01 => 1000,
                    0x02 => 500,
                    0x08 => 125,
                    _ => return Err(RazerValidationError::UnsupportedPollingRate(0).into()),
                };
            }
            (0x04, 0x85) => {
                let xb = dev.dpi_x.to_be_bytes();
                let yb = dev.dpi_y.to_be_bytes();
                resp.arguments[1] = xb[0];
                resp.arguments[2] = xb[1];
                resp.arguments[3] = yb[0];
                resp.arguments[4] = yb[1];
            }
            (0x04, 0x05) => {
                let x = u16::from_be_bytes([request.arguments[1], request.arguments[2]]);
                let y = u16::from_be_bytes([request.arguments[3], request.arguments[4]]);
                dev.dpi_x = x;
                dev.dpi_y = y;
            }
            (0x04, 0x86) => {
                resp.data_size = 0x26;
                resp.arguments[1] = dev.active_stage as u8;
                resp.arguments[2] = dev.dpi_stages.len() as u8;
                let mut offset = 3;
                for (i, &(x, y)) in dev.dpi_stages.iter().enumerate() {
                    let xb = x.to_be_bytes();
                    let yb = y.to_be_bytes();
                    resp.arguments[offset] = i as u8;
                    resp.arguments[offset + 1] = xb[0];
                    resp.arguments[offset + 2] = xb[1];
                    resp.arguments[offset + 3] = yb[0];
                    resp.arguments[offset + 4] = yb[1];
                    offset += 7;
                }
            }
            (0x04, 0x06) => {
                let active = request.arguments[1] as usize;
                let count = request.arguments[2] as usize;
                if count == 0 || count > DeviceDescriptor::MAX_DPI_STAGES {
                    resp.status = RazerReportStatus::Failure as u8;
                } else {
                    let mut stages = Vec::with_capacity(count);
                    let mut offset = 4;
                    for _ in 0..count {
                        let x = u16::from_be_bytes([request.arguments[offset], request.arguments[offset + 1]]);
                        let y = u16::from_be_bytes([request.arguments[offset + 2], request.arguments[offset + 3]]);
                        stages.push((x, y));
                        offset += 7;
                    }
                    dev.active_stage = active.clamp(1, count);
                    if let Some(&(ax, ay)) = stages.get(dev.active_stage - 1) {
                        dev.dpi_x = ax;
                        dev.dpi_y = ay;
                    }
                    dev.dpi_stages = stages;
                }
            }
            (0x02, 0x94) => {
                if !dev.wheel_supported {
                    resp.status = RazerReportStatus::NotSupported as u8;
                } else {
                    resp.arguments[1] = dev.scroll_mode as u8;
                }
            }
            (0x02, 0x14) => {
                if !dev.wheel_supported {
                    resp.status = RazerReportStatus::NotSupported as u8;
                } else if let Some(m) = ScrollWheelMode::from_u8(request.arguments[1]) {
                    dev.scroll_mode = m;
                }
            }
            (0x02, 0x96) => {
                if !dev.wheel_supported {
                    resp.status = RazerReportStatus::NotSupported as u8;
                } else {
                    resp.arguments[1] = u8::from(dev.scroll_accel);
                }
            }
            (0x02, 0x16) => {
                if !dev.wheel_supported {
                    resp.status = RazerReportStatus::NotSupported as u8;
                } else {
                    dev.scroll_accel = request.arguments[1] != 0;
                }
            }
            (0x02, 0x97) => {
                if !dev.wheel_supported {
                    resp.status = RazerReportStatus::NotSupported as u8;
                } else {
                    resp.arguments[1] = u8::from(dev.smart_reel);
                }
            }
            (0x02, 0x17) => {
                if !dev.wheel_supported {
                    resp.status = RazerReportStatus::NotSupported as u8;
                } else {
                    dev.smart_reel = request.arguments[1] != 0;
                }
            }
            _ => {
                resp.status = RazerReportStatus::NotSupported as u8;
            }
        }

        resp.refresh_crc();
        Ok(resp)
    }
}

pub struct RazerCommandClient<T: RazerTransport> {
    transport: T,
}

impl<T: RazerTransport> RazerCommandClient<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn execute(&self, report: RazerReport) -> Result<RazerReport, RazerCommandError> {
        for _ in 0..DeviceDescriptor::MAX_COMMAND_RETRIES {
            let resp = self.transport.send_and_receive(report)?;
            match resp.response_status() {
                Some(RazerReportStatus::Successful) => return Ok(resp),
                Some(RazerReportStatus::Busy) | Some(RazerReportStatus::NewCommand) => continue,
                Some(RazerReportStatus::NotSupported) => return Err(RazerCommandError::NotSupported),
                _ => return Err(RazerCommandError::DeviceFailure(resp.status)),
            }
        }
        Err(RazerCommandError::BusyTimeout)
    }

    pub fn read_state(&self) -> Result<DeviceState, RazerCommandError> {
        if !self.transport.is_connected() {
            return Err(RazerCommandError::Disconnected);
        }
        let bat = self.execute(RazerReport::get_battery_level())?;
        let chg = self.execute(RazerReport::get_charging_status())?;
        let poll = self.execute(RazerReport::get_polling_rate())?;
        let dpi = self.execute(RazerReport::get_dpi())?;
        let stages_resp = self.execute(RazerReport::get_dpi_stages())?;

        let (active_stage, pairs) = stages_resp.decode_dpi_stages()?;
        let (dx, dy) = dpi.decode_dpi();
        Ok(DeviceState {
            is_connected: true,
            battery_percent: Some(bat.decode_battery_percent()),
            is_charging: chg.decode_charging(),
            dpi_x: Some(dx),
            dpi_y: Some(dy),
            dpi_stages: pairs.iter().map(|p| p.0).collect(),
            dpi_stages_y: pairs.iter().map(|p| p.1).collect(),
            active_dpi_stage: Some(active_stage),
            polling_rate_hz: poll.decode_polling_rate_hz(),
        })
    }

    pub fn probe_wheel_capability(&self) -> WheelHardwareCapability {
        let map_res = |rep: RazerReport| match self.execute(rep) {
            Ok(_) => CapabilityResult::Supported,
            Err(RazerCommandError::NotSupported) => CapabilityResult::NotSupported,
            Err(_) => CapabilityResult::Unknown,
        };
        WheelHardwareCapability {
            scroll_mode: map_res(RazerReport::get_scroll_mode()),
            acceleration: map_res(RazerReport::get_scroll_acceleration()),
            smart_reel: map_res(RazerReport::get_scroll_smart_reel()),
        }
    }

    pub fn read_wheel_state(&self, cap: WheelHardwareCapability) -> HardwareWheelSettings {
        HardwareWheelSettings {
            scroll_mode: if cap.scroll_mode == CapabilityResult::Supported {
                self.execute(RazerReport::get_scroll_mode())
                    .ok()
                    .and_then(|r| r.decode_scroll_mode())
            } else {
                None
            },
            acceleration_enabled: if cap.acceleration == CapabilityResult::Supported {
                self.execute(RazerReport::get_scroll_acceleration())
                    .ok()
                    .map(|r| r.decode_bool_argument())
            } else {
                None
            },
            smart_reel_enabled: if cap.smart_reel == CapabilityResult::Supported {
                self.execute(RazerReport::get_scroll_smart_reel())
                    .ok()
                    .map(|r| r.decode_bool_argument())
            } else {
                None
            },
        }
    }
}

pub struct HardwarePendingDetector;

impl HardwarePendingDetector {
    pub fn has_pending_changes(
        profile: Option<&MouseProfile>,
        last_applied: Option<&HardwareProfileSettings>,
    ) -> bool {
        match (profile, last_applied) {
            (Some(p), Some(last)) => HardwareProfileSettings::from(p) != *last,
            _ => false,
        }
    }

    pub fn pending_fields(
        profile: &MouseProfile,
        last_applied: &HardwareProfileSettings,
    ) -> Vec<HardwareApplyField> {
        let mut fields = Vec::new();
        if profile.dpi_stages != last_applied.dpi_stages
            || profile.resolved_dpi_stages_y() != last_applied.dpi_stages_y
            || profile.active_stage != last_applied.active_stage
        {
            fields.push(HardwareApplyField::DpiStages);
        }
        let last_active_x = if last_applied.dpi_stages.is_empty() {
            DeviceDescriptor::MIN_DPI
        } else {
            last_applied.dpi_stages
                [last_applied.active_stage.saturating_sub(1).min(last_applied.dpi_stages.len() - 1)]
        };
        let last_active_y = if last_applied.dpi_stages_y.is_empty() {
            DeviceDescriptor::MIN_DPI
        } else {
            last_applied.dpi_stages_y
                [last_applied.active_stage.saturating_sub(1).min(last_applied.dpi_stages_y.len() - 1)]
        };
        if profile.active_dpi() != last_active_x || profile.active_dpi_y() != last_active_y {
            fields.push(HardwareApplyField::Dpi);
        }
        if profile.polling_rate_hz != last_applied.polling_rate_hz {
            fields.push(HardwareApplyField::PollingRate);
        }
        if profile.wheel_settings.hardware.scroll_mode != last_applied.wheel.scroll_mode {
            fields.push(HardwareApplyField::ScrollMode);
        }
        if profile.wheel_settings.hardware.acceleration_enabled
            != last_applied.wheel.acceleration_enabled
        {
            fields.push(HardwareApplyField::Acceleration);
        }
        if profile.wheel_settings.hardware.smart_reel_enabled
            != last_applied.wheel.smart_reel_enabled
        {
            fields.push(HardwareApplyField::SmartReel);
        }
        fields
    }
}

pub struct HardwareProfileApplier;

impl HardwareProfileApplier {
    pub fn plan(
        current: &DeviceState,
        target: &MouseProfile,
        wheel_current: &HardwareWheelSettings,
        cap: WheelHardwareCapability,
    ) -> HardwareApplyPlan {
        let mut plan = HardwareApplyPlan::default();
        if current.dpi_stages != target.dpi_stages
            || current.dpi_stages_y != target.resolved_dpi_stages_y()
            || current.active_dpi_stage != Some(target.active_stage)
        {
            plan.set_dpi_stages = true;
        }
        if current.dpi_x != Some(target.active_dpi()) || current.dpi_y != Some(target.active_dpi_y()) {
            plan.set_dpi = true;
        }
        if current.polling_rate_hz != Some(target.polling_rate_hz) {
            plan.set_polling = true;
        }
        let req = &target.wheel_settings.hardware;
        if let (Some(mode), CapabilityResult::Supported, Some(cur)) =
            (req.scroll_mode, cap.scroll_mode, wheel_current.scroll_mode)
            && mode != cur
        {
            plan.set_scroll_mode = true;
        }
        if let (Some(en), CapabilityResult::Supported, Some(cur)) =
            (req.acceleration_enabled, cap.acceleration, wheel_current.acceleration_enabled)
            && en != cur
        {
            plan.set_acceleration = true;
        }
        if let (Some(en), CapabilityResult::Supported, Some(cur)) =
            (req.smart_reel_enabled, cap.smart_reel, wheel_current.smart_reel_enabled)
            && en != cur
        {
            plan.set_smart_reel = true;
        }
        plan
    }

    pub fn apply<T: RazerTransport>(
        target: &MouseProfile,
        client: &RazerCommandClient<T>,
        cap: WheelHardwareCapability,
        is_still_current: &dyn Fn() -> bool,
    ) -> Result<HardwareApplyResult, RazerCommandError> {
        let current = client.read_state()?;
        if !is_still_current() {
            return Ok(HardwareApplyResult::Superseded);
        }
        let wheel_cur = client.read_wheel_state(cap);
        let plan = Self::plan(&current, target, &wheel_cur, cap);
        if !is_still_current() {
            return Ok(HardwareApplyResult::Superseded);
        }
        if plan.is_empty() {
            return Ok(HardwareApplyResult::Verified);
        }

        if plan.set_dpi_stages {
            let pairs: Vec<(u16, u16)> = target
                .dpi_stages
                .iter()
                .copied()
                .zip(target.resolved_dpi_stages_y())
                .collect();
            client.execute(RazerReport::set_dpi_stages_xy(target.active_stage, &pairs)?)?;
        }
        if !is_still_current() {
            return Ok(HardwareApplyResult::Superseded);
        }
        if plan.set_dpi {
            client.execute(RazerReport::set_dpi(target.active_dpi(), target.active_dpi_y())?)?;
        }
        if plan.set_polling {
            client.execute(RazerReport::set_polling_rate(target.polling_rate_hz)?)?;
        }
        if plan.set_scroll_mode
            && let Some(m) = target.wheel_settings.hardware.scroll_mode
        {
            client.execute(RazerReport::set_scroll_mode(m))?;
        }
        if plan.set_acceleration
            && let Some(e) = target.wheel_settings.hardware.acceleration_enabled
        {
            client.execute(RazerReport::set_scroll_acceleration(e))?;
        }
        if plan.set_smart_reel
            && let Some(e) = target.wheel_settings.hardware.smart_reel_enabled
        {
            client.execute(RazerReport::set_scroll_smart_reel(e))?;
        }

        // Readback verification
        if !is_still_current() {
            return Ok(HardwareApplyResult::Superseded);
        }
        let readback = client.read_state()?;
        let mut mismatches = Vec::new();
        if readback.dpi_stages != target.dpi_stages
            || readback.dpi_stages_y != target.resolved_dpi_stages_y()
            || readback.active_dpi_stage != Some(target.active_stage)
        {
            mismatches.push(HardwareApplyField::DpiStages);
        }
        if readback.dpi_x != Some(target.active_dpi()) || readback.dpi_y != Some(target.active_dpi_y())
        {
            mismatches.push(HardwareApplyField::Dpi);
        }
        if readback.polling_rate_hz != Some(target.polling_rate_hz) {
            mismatches.push(HardwareApplyField::PollingRate);
        }
        if mismatches.is_empty() {
            Ok(HardwareApplyResult::Verified)
        } else {
            Ok(HardwareApplyResult::Unverified { mismatches })
        }
    }
}

#[derive(Debug, Default)]
pub struct LatestHardwareApplyGate {
    generation: AtomicU64,
}

impl LatestHardwareApplyGate {
    pub fn issue(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn current_generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub fn is_current(&self, candidate: u64) -> bool {
        self.generation.load(Ordering::Acquire) == candidate
    }
}
