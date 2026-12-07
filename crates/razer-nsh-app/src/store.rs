use nsh_core::prelude::*;
use razer_core::{
    AppProfileSwitchCoordinator, BatteryHistoryStore, ButtonAction, DeviceDescriptor, DeviceState,
    HardwareApplyField, HardwareApplyResult, HardwareProfileApplier, HardwareProfileSettings,
    LatestHardwareApplyGate, MenuBarDisplayMode, MouseProfile, PhysicalControl, ProfileBundle,
    ProfileImportMode, ProfilePortability, ProfilePreset, ProfileSafetyValidator, ProfileStore,
    RazerReport, ScrollDirection, ScrollWheelMode, ShortcutPreset, WheelHardwareCapability,
};
use razer_hid_macos::ViperTransportBackend;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Overview,
    Performance,
    Buttons,
    Wheel,
    Profiles,
    Diagnostics,
}

impl Section {
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Performance,
        Self::Buttons,
        Self::Wheel,
        Self::Profiles,
        Self::Diagnostics,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Performance => "Performance",
            Self::Buttons => "Buttons",
            Self::Wheel => "Wheel",
            Self::Profiles => "Profiles",
            Self::Diagnostics => "Diagnostics",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaptureEntry {
    pub seq: u64,
    pub timestamp: SharedString,
    pub source: &'static str,
    pub outcome: &'static str,
}

#[derive(Clone)]
pub struct ViperState {
    pub section: Section,
    pub popover_mode: bool,
    pub independent_xy: bool,
    pub auto_switch_enabled: bool,
    pub launch_at_login: bool,
    pub emergency_paused: bool,
    pub selected_button: PhysicalControl,
    pub bundle: ProfileBundle,
    pub backend: Arc<ViperTransportBackend>,
    pub device_state: DeviceState,
    pub wheel_cap: WheelHardwareCapability,
    pub last_applied: Option<HardwareProfileSettings>,
    pub apply_gate: Arc<LatestHardwareApplyGate>,
    pub apply_status: SharedString,
    pub hud_banner: Option<SharedString>,
    pub last_report_hex: SharedString,
    pub import_export_buffer: String,
    pub menubar_mode: MenuBarDisplayMode,
    pub battery_history: BatteryHistoryStore,
    pub auto_switch: AppProfileSwitchCoordinator,
    pub pending_fields: Vec<HardwareApplyField>,
    pub capture_log: Vec<CaptureEntry>,
}

impl Default for ViperState {
    fn default() -> Self {
        let backend = Arc::new(ViperTransportBackend::open_best_available());
        let client = backend.command_client();
        let device_state = client.read_state().unwrap_or_default();
        let wheel_cap = client.probe_wheel_capability();
        let bundle = ProfileStore::default_bundle();

        let mut battery_history = BatteryHistoryStore::new(60, 0);
        for i in 0..12 {
            battery_history.record((95u8).saturating_sub(i as u8), false, (i as i64) * 600);
        }

        let mut capture_log = Vec::with_capacity(5_000);
        for i in 0..5_000usize {
            let source = match i % 5 {
                0 => "SideButton1",
                1 => "SideButton2",
                2 => "DpiButton",
                3 => "WheelScroll",
                _ => "LeftClick",
            };
            let outcome = if i % 7 == 0 {
                "FireOneShot(⌘[)"
            } else if i % 3 == 0 {
                "ScaledScroll(1.25x)"
            } else {
                "PassThrough"
            };
            capture_log.push(CaptureEntry {
                seq: (i + 1) as u64,
                timestamp: format!("14:{:02}:{:02}.{:03}", (i / 60) % 60, i % 60, (i * 17) % 1000).into(),
                source,
                outcome,
            });
        }

        let indep = bundle
            .selected_profile()
            .map(MouseProfile::has_independent_xy_dpi)
            .unwrap_or(false);

        let mut st = Self {
            section: Section::Overview,
            popover_mode: false,
            independent_xy: indep,
            auto_switch_enabled: true,
            launch_at_login: false,
            emergency_paused: false,
            selected_button: PhysicalControl::SideButton1,
            bundle,
            backend,
            device_state,
            wheel_cap,
            last_applied: None,
            apply_gate: Arc::new(LatestHardwareApplyGate::default()),
            apply_status: "Ready (Synced)".into(),
            hud_banner: None,
            last_report_hex: RazerReport::get_dpi_stages().format_hex().into(),
            import_export_buffer: String::new(),
            menubar_mode: MenuBarDisplayMode::IconBatteryAndDpi,
            battery_history,
            auto_switch: AppProfileSwitchCoordinator::default(),
            pending_fields: Vec::new(),
            capture_log,
        };
        st.apply_to_hardware();
        st
    }
}

impl ViperState {
    pub fn active_profile(&self) -> &MouseProfile {
        self.bundle.selected_profile().expect("at least one profile")
    }

    pub fn active_profile_mut(&mut self) -> &mut MouseProfile {
        let sel = self.bundle.selected_profile_id;
        let idx = sel
            .and_then(|id| self.bundle.profiles.iter().position(|p| p.id == id))
            .unwrap_or(0);
        &mut self.bundle.profiles[idx]
    }

    pub fn apply_to_hardware(&mut self) {
        let apply_gen = self.apply_gate.issue();
        let client = self.backend.command_client();
        let target = self.active_profile().clone();
        if let Ok(rep) = RazerReport::set_dpi(target.active_dpi(), target.active_dpi_y()) {
            self.last_report_hex = rep.format_hex().into();
        }
        match HardwareProfileApplier::apply(&target, &client, self.wheel_cap, &|| {
            self.apply_gate.is_current(apply_gen)
        }) {
            Ok(HardwareApplyResult::Verified) => {
                self.apply_status = "Verified on Hardware".into();
                self.last_applied = Some(HardwareProfileSettings::from(&target));
                if let Ok(s) = client.read_state() {
                    self.device_state = s;
                }
            }
            Ok(HardwareApplyResult::Unverified { mismatches }) => {
                self.apply_status = format!("Unverified ({} fields)", mismatches.len()).into();
            }
            Ok(HardwareApplyResult::Superseded) => {
                self.apply_status = "Superseded".into();
            }
            Err(e) => {
                self.apply_status = format!("Error: {e}").into();
            }
        }
        if let Some(last) = &self.last_applied {
            self.pending_fields =
                razer_core::HardwarePendingDetector::pending_fields(self.active_profile(), last);
        }
    }
}

fn state() -> Signal<ViperState> {
    global::<ViperState>()
}

pub fn get_state() -> ViperState {
    state().get()
}

pub fn section() -> Section {
    state().with(|s| s.section)
}

pub fn set_section(sec: Section) {
    state().update(|s| s.section = sec);
}

pub fn toggle_popover() {
    state().update(|s| s.popover_mode = !s.popover_mode);
}

pub fn select_stage(stage_1_based: usize) {
    state().update(|s| {
        let max_s = s.active_profile().dpi_stages.len();
        let clamped = stage_1_based.clamp(1, max_s);
        s.active_profile_mut().active_stage = clamped;
        s.apply_to_hardware();
        let x = s.active_profile().active_dpi();
        let y = s.active_profile().active_dpi_y();
        s.hud_banner = Some(if s.independent_xy {
            format!("Stage {clamped}: {x} × {y} DPI").into()
        } else {
            format!("Stage {clamped}: {x} DPI").into()
        });
    });
}

pub fn toggle_independent_xy(enable: bool) {
    state().update(|s| {
        s.independent_xy = enable;
        let p = s.active_profile_mut();
        if enable {
            if p.dpi_stages_y.is_none() {
                p.dpi_stages_y = Some(p.dpi_stages.clone());
            }
        } else {
            p.dpi_stages_y = None;
        }
        s.apply_to_hardware();
    });
}

pub fn set_xy_dpi(new_x: u16, new_y: u16) {
    state().update(|s| {
        let xy = s.independent_xy;
        let p = s.active_profile_mut();
        let idx = p.active_stage.saturating_sub(1).min(p.dpi_stages.len() - 1);
        p.dpi_stages[idx] = new_x.clamp(DeviceDescriptor::MIN_DPI, DeviceDescriptor::MAX_DPI);
        if xy {
            let mut ys = p.resolved_dpi_stages_y();
            ys[idx] = new_y.clamp(DeviceDescriptor::MIN_DPI, DeviceDescriptor::MAX_DPI);
            p.dpi_stages_y = Some(ys);
        } else {
            p.dpi_stages_y = None;
        }
        s.apply_to_hardware();
    });
}

pub fn set_polling_rate(hz: u16) {
    state().update(|s| {
        s.active_profile_mut().polling_rate_hz = hz;
        s.apply_to_hardware();
        s.hud_banner = Some(format!("Polling: {hz} Hz").into());
    });
}

pub fn set_selected_button(ctrl: PhysicalControl) {
    state().update(|s| s.selected_button = ctrl);
}

pub fn assign_button(ctrl: PhysicalControl, action: ButtonAction) {
    state().update(|s| {
        let label = format!("{} -> {}", ctrl.display_name(), action.display_name());
        s.active_profile_mut().button_mappings.insert(ctrl, action);
        s.hud_banner = Some(label.into());
    });
}

pub fn set_wheel_mode(mode: ScrollWheelMode) {
    state().update(|s| {
        s.active_profile_mut().wheel_settings.hardware.scroll_mode = Some(mode);
        s.apply_to_hardware();
        s.hud_banner = Some(format!("Wheel Mode: {:?}", mode).into());
    });
}

pub fn set_wheel_direction(dir: ScrollDirection) {
    state().update(|s| {
        s.active_profile_mut().wheel_settings.software.scroll_direction = dir;
        s.hud_banner = Some(format!("Direction: {}", dir.display_name()).into());
    });
}

pub fn set_wheel_speed(speed: f64) {
    state().update(|s| {
        s.active_profile_mut()
            .wheel_settings
            .software
            .vertical_speed_multiplier = razer_core::SoftwareWheelSettings::sanitized_speed_multiplier(speed);
    });
}

pub fn select_profile(id: Uuid) {
    state().update(|s| {
        s.bundle.selected_profile_id = Some(id);
        s.auto_switch.record_manual_selection(id);
        s.independent_xy = s.active_profile().has_independent_xy_dpi();
        s.apply_to_hardware();
        let name = s.active_profile().name.clone();
        s.hud_banner = Some(format!("Profile: {name}").into());
    });
}

pub fn add_preset(preset: ProfilePreset) {
    state().update(|s| {
        let mut p = preset.make_profile();
        if s.bundle.profiles.iter().any(|x| x.name == p.name) {
            p.name = format!("{} Copy", p.name);
        }
        let id = p.id;
        s.bundle.profiles.push(p);
        s.bundle.selected_profile_id = Some(id);
        s.apply_to_hardware();
        s.hud_banner = Some(format!("Added preset: {}", preset.name).into());
    });
}

pub fn reset_active_profile() {
    state().update(|s| {
        let p = s.active_profile_mut();
        p.button_mappings = PhysicalControl::default_mappings();
        p.wheel_settings = razer_core::WheelSettings::default();
        p.remapper_enabled = false;
        s.apply_to_hardware();
        s.hud_banner = Some("Profile controls reset to defaults".into());
    });
}

pub fn export_json() {
    state().update(|s| {
        if let Ok(json) = ProfilePortability::export_bundle_json(&s.bundle) {
            s.import_export_buffer = json;
            s.hud_banner = Some("Exported profile bundle JSON".into());
        }
    });
}

pub fn import_merge_from_buffer() {
    state().update(|s| {
        if let Ok(res) = ProfilePortability::import_bundle(
            s.import_export_buffer.as_bytes(),
            &s.bundle,
            ProfileImportMode::Merge,
        ) {
            s.bundle = res.bundle;
            s.hud_banner = Some(format!("Imported {} profile(s)", res.imported_count).into());
        } else {
            s.hud_banner = Some("Invalid profile JSON".into());
        }
    });
}

pub fn toggle_emergency_pause() {
    state().update(|s| {
        s.emergency_paused = !s.emergency_paused;
        s.hud_banner = Some(if s.emergency_paused {
            "Remapper EMERGENCY PAUSED".into()
        } else {
            "Remapper resumed".into()
        });
    });
}

pub fn dismiss_hud() {
    state().update(|s| s.hud_banner = None);
}

pub fn tray_summary() -> SharedString {
    state().with(|s| {
        let p = s.active_profile();
        s.menubar_mode
            .format_label(
                s.device_state.is_connected,
                s.device_state.battery_percent,
                s.device_state.is_charging,
                p.active_dpi(),
                &p.name,
            )
            .unwrap_or_else(|| "Viper".into())
            .into()
    })
}

pub fn diag_count() -> usize {
    state().with(|s| s.capture_log.len())
}

pub fn diag_keys() -> Vec<u64> {
    state().with(|s| s.capture_log.iter().map(|e| e.seq).collect())
}

pub fn diag_at(idx: usize) -> Option<CaptureEntry> {
    state().with(|s| s.capture_log.get(idx).cloned())
}

pub fn active_warnings() -> usize {
    state().with(|s| ProfileSafetyValidator::mapping_warnings(s.active_profile()).len())
}

pub fn macos_shortcuts() -> &'static [ShortcutPreset] {
    ShortcutPreset::MACOS_PRESETS
}
