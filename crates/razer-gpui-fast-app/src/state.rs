use razer_core::{
    AppProfileSwitchCoordinator, BatteryHistoryStore, ButtonAction, DeviceDescriptor, DeviceState,
    HardwareApplyField, HardwareApplyResult, HardwareProfileApplier, HardwareProfileSettings,
    LatestHardwareApplyGate, MenuBarDisplayMode, MouseButtonTarget, MouseProfile, PhysicalControl,
    ProfileBundle, ProfileImportMode, ProfilePortability, ProfilePreset, ProfileSafetyValidator,
    ProfileStore, RazerReport, ScrollDirection, ScrollWheelMode, ShortcutPreset,
    WheelHardwareCapability,
};
use razer_hid_macos::ViperTransportBackend;
use std::rc::Rc;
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

    pub const fn nav_id(self) -> &'static str {
        match self {
            Self::Overview => "nav-overview",
            Self::Performance => "nav-performance",
            Self::Buttons => "nav-buttons",
            Self::Wheel => "nav-wheel",
            Self::Profiles => "nav-profiles",
            Self::Diagnostics => "nav-diagnostics",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CaptureEntry {
    pub seq: u64,
    pub timestamp: String,
    pub source: &'static str,
    pub outcome: &'static str,
}

pub struct ViperState {
    pub popover_mode: bool,
    pub dark_mode: bool,
    pub section: Section,
    pub bundle: ProfileBundle,
    pub backend: ViperTransportBackend,
    pub device_state: DeviceState,
    pub wheel_cap: WheelHardwareCapability,
    pub last_applied_hw: Option<HardwareProfileSettings>,
    pub apply_gate: LatestHardwareApplyGate,
    pub apply_status: String,
    pub hud_banner: Option<String>,
    pub battery_history: BatteryHistoryStore,
    pub auto_switch: AppProfileSwitchCoordinator,
    pub auto_switch_enabled: bool,
    pub menubar_mode: MenuBarDisplayMode,
    pub selected_button: PhysicalControl,
    pub independent_xy: bool,
    pub capture_log: Rc<Vec<CaptureEntry>>,
    pub last_report_hex: String,
    pub import_export_buffer: String,
    pub pending_fields: Vec<HardwareApplyField>,
    pub frame_counter: u64,
}

impl ViperState {
    pub fn new(popover_mode: bool) -> Self {
        let backend = ViperTransportBackend::open_best_available();
        let client = backend.command_client();
        let device_state = client.read_state().unwrap_or_default();
        let wheel_cap = client.probe_wheel_capability();
        let bundle = ProfileStore::default_bundle();

        let mut battery_history = BatteryHistoryStore::new(60, 0);
        for i in 0..12 {
            battery_history.record((95u8).saturating_sub(i as u8), false, (i as i64) * 600);
        }

        let mut log = Vec::with_capacity(5_000);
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
            log.push(CaptureEntry {
                seq: (i + 1) as u64,
                timestamp: format!("14:{:02}:{:02}.{:03}", (i / 60) % 60, i % 60, (i * 17) % 1000),
                source,
                outcome,
            });
        }

        let indep = bundle
            .selected_profile()
            .map(MouseProfile::has_independent_xy_dpi)
            .unwrap_or(false);

        let mut st = Self {
            popover_mode,
            dark_mode: true,
            section: Section::Overview,
            bundle,
            backend,
            device_state,
            wheel_cap,
            last_applied_hw: None,
            apply_gate: LatestHardwareApplyGate::default(),
            apply_status: "Ready (Synced)".into(),
            hud_banner: None,
            battery_history,
            auto_switch: AppProfileSwitchCoordinator::default(),
            auto_switch_enabled: true,
            menubar_mode: MenuBarDisplayMode::IconBatteryAndDpi,
            selected_button: PhysicalControl::SideButton1,
            independent_xy: indep,
            capture_log: Rc::new(log),
            last_report_hex: RazerReport::get_dpi_stages().format_hex(),
            import_export_buffer: String::new(),
            pending_fields: Vec::new(),
            frame_counter: 0,
        };
        st.apply_to_hardware();
        st
    }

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

    pub fn select_stage(&mut self, stage_1_based: usize) {
        let count = self.active_profile().dpi_stages.len();
        let clamped = stage_1_based.clamp(1, count);
        self.active_profile_mut().active_stage = clamped;
        self.apply_to_hardware();
        let x = self.active_profile().active_dpi();
        let y = self.active_profile().active_dpi_y();
        self.hud_banner = Some(if self.independent_xy {
            format!("Stage {clamped}: {x} × {y} DPI")
        } else {
            format!("Stage {clamped}: {x} DPI")
        });
    }

    pub fn set_polling_rate(&mut self, hz: u16) {
        self.active_profile_mut().polling_rate_hz = hz;
        self.apply_to_hardware();
        self.hud_banner = Some(format!("Polling: {hz} Hz"));
    }

    pub fn toggle_independent_xy(&mut self, enable: bool) {
        self.independent_xy = enable;
        let p = self.active_profile_mut();
        if enable {
            if p.dpi_stages_y.is_none() {
                p.dpi_stages_y = Some(p.dpi_stages.clone());
            }
        } else {
            p.dpi_stages_y = None;
        }
        self.refresh_pending();
    }

    pub fn set_xy_dpi(&mut self, new_x: u16, new_y: u16) {
        let xy = self.independent_xy;
        let p = self.active_profile_mut();
        let idx = p.active_stage.saturating_sub(1).min(p.dpi_stages.len() - 1);
        p.dpi_stages[idx] = new_x.clamp(DeviceDescriptor::MIN_DPI, DeviceDescriptor::MAX_DPI);
        if xy {
            let mut ys = p.resolved_dpi_stages_y();
            ys[idx] = new_y.clamp(DeviceDescriptor::MIN_DPI, DeviceDescriptor::MAX_DPI);
            p.dpi_stages_y = Some(ys);
        } else {
            p.dpi_stages_y = None;
        }
        self.refresh_pending();
    }

    pub fn select_profile(&mut self, id: Uuid) {
        self.bundle.selected_profile_id = Some(id);
        self.auto_switch.record_manual_selection(id);
        self.independent_xy = self.active_profile().has_independent_xy_dpi();
        self.apply_to_hardware();
        self.hud_banner = Some(format!("Profile: {}", self.active_profile().name));
    }

    pub fn add_preset(&mut self, preset: &ProfilePreset) {
        let mut p = preset.make_profile();
        if self.bundle.profiles.iter().any(|x| x.name == p.name) {
            p.name = format!("{} Copy", p.name);
        }
        let id = p.id;
        self.bundle.profiles.push(p);
        self.select_profile(id);
    }

    pub fn apply_to_hardware(&mut self) {
        let apply_gen = self.apply_gate.issue();
        let client = self.backend.command_client();
        let target = self.active_profile().clone();
        if let Ok(rep) = RazerReport::set_dpi(target.active_dpi(), target.active_dpi_y()) {
            self.last_report_hex = rep.format_hex();
        }
        match HardwareProfileApplier::apply(&target, &client, self.wheel_cap, &|| {
            self.apply_gate.is_current(apply_gen)
        }) {
            Ok(HardwareApplyResult::Verified) => {
                self.apply_status = "Verified on Hardware".into();
                self.last_applied_hw = Some(HardwareProfileSettings::from(&target));
                if let Ok(s) = client.read_state() {
                    self.device_state = s;
                }
            }
            Ok(HardwareApplyResult::Unverified { mismatches }) => {
                self.apply_status = format!("Unverified ({} fields)", mismatches.len());
            }
            Ok(HardwareApplyResult::Superseded) => {
                self.apply_status = "Superseded".into();
            }
            Err(e) => {
                self.apply_status = format!("Error: {e}");
            }
        }
        self.refresh_pending();
    }

    pub fn refresh_pending(&mut self) {
        if let Some(last) = &self.last_applied_hw {
            self.pending_fields =
                razer_core::HardwarePendingDetector::pending_fields(self.active_profile(), last);
        }
    }

    pub fn export_json(&mut self) {
        if let Ok(json) = ProfilePortability::export_bundle_json(&self.bundle) {
            self.import_export_buffer = json;
            self.hud_banner = Some("Exported profile bundle JSON".into());
        }
    }

    pub fn import_merge(&mut self) {
        if let Ok(res) = ProfilePortability::import_bundle(
            self.import_export_buffer.as_bytes(),
            &self.bundle,
            ProfileImportMode::Merge,
        ) {
            self.bundle = res.bundle;
            self.hud_banner = Some(format!("Imported {} profile(s)", res.imported_count));
        }
    }

    pub fn set_button_action(&mut self, ctrl: PhysicalControl, act: ButtonAction) {
        self.active_profile_mut().button_mappings.insert(ctrl, act.clone());
        self.hud_banner = Some(format!("{} -> {}", ctrl.display_name(), act.display_name()));
    }

    pub fn button_warnings(&self) -> usize {
        ProfileSafetyValidator::mapping_warnings(self.active_profile()).len()
    }

    pub fn menu_bar_preview(&self) -> String {
        self.menubar_mode
            .format_label(
                self.device_state.is_connected,
                self.device_state.battery_percent,
                self.device_state.is_charging,
                self.active_profile().active_dpi(),
                &self.active_profile().name,
            )
            .unwrap_or_else(|| "Viper".into())
    }

    pub fn set_scroll_mode(&mut self, m: ScrollWheelMode) {
        self.active_profile_mut().wheel_settings.hardware.scroll_mode = Some(m);
        self.apply_to_hardware();
    }

    pub fn set_scroll_dir(&mut self, d: ScrollDirection) {
        self.active_profile_mut().wheel_settings.software.scroll_direction = d;
    }

    pub fn shortcuts() -> &'static [ShortcutPreset] {
        ShortcutPreset::MACOS_PRESETS
    }

    pub fn mouse_targets() -> &'static [MouseButtonTarget] {
        &MouseButtonTarget::ALL
    }
}
