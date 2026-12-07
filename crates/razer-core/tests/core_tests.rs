use razer_core::*;
use std::collections::BTreeMap;
use uuid::Uuid;

// --- Protocol & CRC tests ---

#[test]
fn report_length_and_crc_verification() {
    let rep = RazerReport::get_battery_level();
    let bytes = rep.to_bytes();
    assert_eq!(bytes.len(), 90);
    assert_eq!(rep.transaction_id, DeviceDescriptor::TRANSACTION_ID);
    assert_eq!(rep.command_class, 0x07);
    assert_eq!(rep.command_id, 0x80);
    assert!(rep.has_valid_crc());
    let roundtrip = RazerReport::from_bytes(&bytes).unwrap();
    assert_eq!(rep, roundtrip);
}

#[test]
fn report_invalid_length_and_datasize_errors() {
    let err = RazerReport::from_bytes(&[0u8; 89]).unwrap_err();
    assert_eq!(
        err,
        RazerReportError::InvalidLength {
            expected: 90,
            actual: 89
        }
    );
    let mut bad = [0u8; 90];
    bad[5] = 81;
    assert_eq!(RazerReport::from_bytes(&bad).unwrap_err(), RazerReportError::InvalidDataSize(81));
}

#[test]
fn report_polling_rate_encode_decode() {
    for hz in [125u16, 500, 1000] {
        let rep = RazerReport::set_polling_rate(hz).unwrap();
        assert_eq!(rep.decode_polling_rate_hz(), Some(hz));
        assert!(rep.has_valid_crc());
    }
    assert_eq!(
        RazerReport::set_polling_rate(250).unwrap_err(),
        RazerValidationError::UnsupportedPollingRate(250)
    );
}

#[test]
fn report_independent_xy_dpi_stages_roundtrip() {
    let stages = [(400, 450), (800, 900), (1600, 1800), (3200, 3600)];
    let rep = RazerReport::set_dpi_stages_xy(3, &stages).unwrap();
    assert!(rep.has_valid_crc());
    let (active, decoded) = rep.decode_dpi_stages().unwrap();
    assert_eq!(active, 3);
    assert_eq!(decoded, stages);
}

#[test]
fn report_dpi_bounds_and_truncation() {
    assert_eq!(
        RazerReport::set_dpi(50, 800).unwrap_err(),
        RazerValidationError::InvalidDpi(50)
    );
    assert_eq!(
        RazerReport::set_dpi(30_001, 800).unwrap_err(),
        RazerValidationError::InvalidDpi(30_001)
    );
    let mut trunc = RazerReport::set_dpi_stages(1, &[800, 1600, 3200]).unwrap();
    trunc.data_size = 10; // needs 3 + 3*7 = 24
    assert!(matches!(
        trunc.decode_dpi_stages().unwrap_err(),
        RazerReportError::TruncatedDpiStagesPayload {
            required_bytes: 24,
            available: 10
        }
    ));
}

#[test]
fn report_battery_percent_scaling() {
    let mut rep = RazerReport::get_battery_level();
    rep.arguments[1] = 255;
    assert_eq!(rep.decode_battery_percent(), 100);
    rep.arguments[1] = 128;
    assert_eq!(rep.decode_battery_percent(), 50);
    rep.arguments[1] = 0;
    assert_eq!(rep.decode_battery_percent(), 0);
}

// --- Models & Safety Validator tests ---

#[test]
fn profile_backward_compatible_v1_json_decode() {
    let id = Uuid::new_v4();
    let v1_json = format!(
        r#"{{
            "id": "{id}",
            "name": "Legacy",
            "dpiStages": [800, 1600],
            "activeStage": 1,
            "pollingRateHz": 1000
        }}"#
    );
    let p: MouseProfile = serde_json::from_str(&v1_json).unwrap();
    assert_eq!(p.name, "Legacy");
    assert_eq!(p.resolved_dpi_stages_y(), vec![800, 1600]);
    assert!(!p.has_independent_xy_dpi());
    assert!(p.associated_app_bundle_ids.is_empty());
    assert!(!p.remapper_enabled);
}

#[test]
fn safety_validator_rejects_blank_name_and_unsafe_urls_and_paths() {
    let mut p = MouseProfile::new("   ", vec![800], 1, 1000);
    assert_eq!(
        ProfileSafetyValidator::validate_profile(&p).unwrap_err(),
        ProfileSafetyError::InvalidProfileName
    );
    p.name = "Valid".into();
    p.button_mappings.insert(
        PhysicalControl::SideButton1,
        ButtonAction::OpenUrl("javascript:alert(1)".into()),
    );
    assert_eq!(
        ProfileSafetyValidator::validate_profile(&p).unwrap_err(),
        ProfileSafetyError::InvalidUrl
    );
    p.button_mappings.insert(
        PhysicalControl::SideButton1,
        ButtonAction::OpenApp("relative/App.app".into()),
    );
    assert_eq!(
        ProfileSafetyValidator::validate_profile(&p).unwrap_err(),
        ProfileSafetyError::InvalidAppPath
    );
    p.button_mappings
        .insert(PhysicalControl::SideButton1, ButtonAction::Passthrough);
    p.associated_app_bundle_ids = vec!["not_a_bundle".into()];
    assert!(matches!(
        ProfileSafetyValidator::validate_profile(&p).unwrap_err(),
        ProfileSafetyError::InvalidBundleId(_)
    ));
}

#[test]
fn safety_validator_detects_missing_primary_click_warning() {
    let mut p = MouseProfile::new("Test", vec![800], 1, 1000);
    assert!(ProfileSafetyValidator::mapping_warnings(&p).is_empty());
    p.button_mappings
        .insert(PhysicalControl::LeftClick, ButtonAction::Disabled);
    assert_eq!(
        ProfileSafetyValidator::mapping_warnings(&p),
        vec![ButtonMappingWarning::PrimaryClickUnavailable]
    );
    // Moving left click to side button 1 resolves the lock-out warning
    p.button_mappings.insert(
        PhysicalControl::SideButton1,
        ButtonAction::MouseButton(MouseButtonTarget::Left),
    );
    assert!(ProfileSafetyValidator::mapping_warnings(&p).is_empty());
}

// --- Hardware client & diff-only applier tests ---

#[test]
fn hardware_client_retries_busy_and_reads_full_state() {
    let mut dev = MockViperDevice::default();
    dev.busy_responses_remaining = 3;
    let transport = MockTransport::new(dev);
    let client = RazerCommandClient::new(transport);
    let state = client.read_state().unwrap();
    assert!(state.is_connected);
    assert_eq!(state.battery_percent, Some(84));
    assert_eq!(state.dpi_x, Some(1600));
    assert_eq!(state.polling_rate_hz, Some(1000));
}

#[test]
fn hardware_applier_only_writes_changed_registers_and_verifies() {
    let transport = MockTransport::default();
    let client = RazerCommandClient::new(transport.clone());
    let mut target = MouseProfile::new("Custom XY", vec![400, 800, 1600], 2, 500);
    target.dpi_stages_y = Some(vec![450, 900, 1800]);
    let cap = client.probe_wheel_capability();
    let res = HardwareProfileApplier::apply(&target, &client, cap, &|| true).unwrap();
    assert_eq!(res, HardwareApplyResult::Verified);

    let state = client.read_state().unwrap();
    assert_eq!(state.dpi_x, Some(800));
    assert_eq!(state.dpi_y, Some(900));
    assert_eq!(state.dpi_stages, vec![400, 800, 1600]);
    assert_eq!(state.dpi_stages_y, vec![450, 900, 1800]);
    assert_eq!(state.polling_rate_hz, Some(500));

    // Second apply should produce empty plan and zero SET writes
    transport.state.lock().unwrap().command_log.clear();
    let res2 = HardwareProfileApplier::apply(&target, &client, cap, &|| true).unwrap();
    assert_eq!(res2, HardwareApplyResult::Verified);
    let writes = transport
        .state
        .lock()
        .unwrap()
        .command_log
        .iter()
        .filter(|(_, cmd)| *cmd < 0x80)
        .count();
    assert_eq!(writes, 0);
}

#[test]
fn hardware_apply_gate_supersedes_stale_generations() {
    let gate = LatestHardwareApplyGate::default();
    let g1 = gate.issue();
    assert!(gate.is_current(g1));
    let g2 = gate.issue();
    assert!(!gate.is_current(g1));
    assert!(gate.is_current(g2));

    let transport = MockTransport::default();
    let client = RazerCommandClient::new(transport);
    let target = MouseProfile::new("FPS", vec![400, 800], 1, 1000);
    let res = HardwareProfileApplier::apply(&target, &client, WheelHardwareCapability::default(), &|| {
        gate.is_current(g1)
    })
    .unwrap();
    assert_eq!(res, HardwareApplyResult::Superseded);
}

#[test]
fn pending_detector_tracks_independent_xy_diffs() {
    let mut p = MouseProfile::new("FPS", vec![800, 1600], 2, 1000);
    let baseline = HardwareProfileSettings::from(&p);
    assert!(!HardwarePendingDetector::has_pending_changes(Some(&p), Some(&baseline)));
    p.dpi_stages_y = Some(vec![800, 2000]);
    assert!(HardwarePendingDetector::has_pending_changes(Some(&p), Some(&baseline)));
    let fields = HardwarePendingDetector::pending_fields(&p, &baseline);
    assert!(fields.contains(&HardwareApplyField::DpiStages));
    assert!(fields.contains(&HardwareApplyField::Dpi));
}

// --- Input Remapper & Circuit Breaker tests ---

#[test]
fn remapper_many_to_one_refcount_hold_and_release() {
    let mut session = ButtonRemapSession::default();
    let mut map = BTreeMap::new();
    map.insert(
        PhysicalControl::SideButton1,
        ButtonAction::MouseButton(MouseButtonTarget::Left),
    );
    map.insert(
        PhysicalControl::SideButton2,
        ButtonAction::MouseButton(MouseButtonTarget::Left),
    );

    assert_eq!(
        session.handle(PhysicalControl::SideButton1, ButtonEventKind::Down, &map),
        RemapButtonOutcome::PostMouse {
            target: MouseButtonTarget::Left,
            is_down: true
        }
    );
    // Second physical button onto same target must not send duplicate down
    assert_eq!(
        session.handle(PhysicalControl::SideButton2, ButtonEventKind::Down, &map),
        RemapButtonOutcome::Consume
    );
    // First release keeps synthetic hold alive
    assert_eq!(
        session.handle(PhysicalControl::SideButton1, ButtonEventKind::Up, &map),
        RemapButtonOutcome::Consume
    );
    // Final release emits synthetic up
    assert_eq!(
        session.handle(PhysicalControl::SideButton2, ButtonEventKind::Up, &map),
        RemapButtonOutcome::PostMouse {
            target: MouseButtonTarget::Left,
            is_down: false
        }
    );
}

#[test]
fn remapper_scroll_scaler_accumulates_fractional_deltas_and_resets_on_reversal() {
    let mut scaler = ScrollDeltaScaler::default();
    assert_eq!(scaler.scale(1, 0.5, false), 0);
    assert_eq!(scaler.scale(1, 0.5, false), 1);
    assert_eq!(scaler.scale(1, 0.25, false), 0);
    // Reversing drops positive residue cleanly
    assert_eq!(scaler.scale(-4, 0.5, false), -2);
    assert_eq!(scaler.scale(2, 1.5, true), -3);
}

#[test]
fn remapper_scroll_throttle_and_shortcut_match() {
    let mut throttle = ScrollActionThrottle::new(0.060);
    assert!(throttle.should_fire(1, 1.00));
    assert!(!throttle.should_fire(1, 1.02));
    // Opposing direction fires immediately
    assert!(throttle.should_fire(-1, 1.03));
    assert!(throttle.should_fire(-1, 1.10));

    let sc = KeyboardShortcut::EMERGENCY_PAUSE;
    assert!(matches_shortcut(&sc, 15, KeyboardShortcut::EMERGENCY_PAUSE.modifier_flags));
    assert!(!matches_shortcut(&sc, 14, KeyboardShortcut::EMERGENCY_PAUSE.modifier_flags));
}

#[test]
fn circuit_breaker_trips_on_third_disable_within_window() {
    let mut cb = TapDisableCircuitBreaker::new();
    assert_eq!(cb.record_disable(1.0), CircuitBreakerDecision::AllowRecovery);
    assert_eq!(cb.record_disable(5.0), CircuitBreakerDecision::AllowRecovery);
    assert!(!cb.is_open());
    assert_eq!(cb.record_disable(9.0), CircuitBreakerDecision::Trip);
    assert!(cb.is_open());
    cb.reset();
    assert!(!cb.is_open());
}

// --- Telemetry, AutoSwitch, Portability & Storage tests ---

#[test]
fn adaptive_poll_policy_and_battery_drain_estimate() {
    assert_eq!(
        AdaptivePollPolicy::interval_seconds(true, false, DeviceRemovalMonitoringStatus::Active, false),
        30
    );
    assert_eq!(
        AdaptivePollPolicy::interval_seconds(true, true, DeviceRemovalMonitoringStatus::Active, false),
        5
    );
    let mut store = BatteryHistoryStore::default();
    store.record(90, false, 0);
    store.record(85, false, 1800);
    let drain = store.estimated_drain_per_hour().unwrap();
    assert!((drain - 10.0).abs() < 1e-6);
}

#[test]
fn app_profile_auto_switch_and_revert() {
    let mut p_fps = MouseProfile::new("Valorant", vec![800], 1, 1000);
    p_fps.associated_app_bundle_ids = vec!["com.riot.valorant".into()];
    let p_work = MouseProfile::new("Work", vec![1600], 1, 500);
    let profiles = vec![p_fps.clone(), p_work.clone()];

    let mut coord = AppProfileSwitchCoordinator::default();
    let d1 = coord.handle_activated_app(
        Some("com.riot.valorant"),
        Some("VALORANT"),
        &profiles,
        Some(p_work.id),
        true,
        "com.example.self",
    );
    assert_eq!(
        d1,
        AppProfileSwitchDecision::SwitchTo {
            profile_id: p_fps.id,
            trigger_app_name: Some("VALORANT".into()),
            is_auto_revert: false
        }
    );
    let d2 = coord.handle_activated_app(
        Some("com.apple.Safari"),
        Some("Safari"),
        &profiles,
        Some(p_fps.id),
        true,
        "com.example.self",
    );
    assert_eq!(
        d2,
        AppProfileSwitchDecision::SwitchTo {
            profile_id: p_work.id,
            trigger_app_name: None,
            is_auto_revert: true
        }
    );
}

#[test]
fn profile_portability_disarms_remapper_and_merges_safely() {
    let mut p = MouseProfile::new("Imported", vec![800, 1600], 2, 1000);
    p.remapper_enabled = true;
    let b = ProfileBundle::new(Some(p.id), vec![p.clone()]);
    let json = ProfilePortability::export_bundle_json(&b).unwrap();
    let existing = ProfileStore::default_bundle();
    let imported = ProfilePortability::import_bundle(json.as_bytes(), &existing, ProfileImportMode::Merge).unwrap();
    assert_eq!(imported.imported_count, 1);
    assert_eq!(imported.bundle.profiles.len(), existing.profiles.len() + 1);
    assert!(!imported.bundle.profiles.last().unwrap().remapper_enabled);
    assert!(!imported.warnings.is_empty());
}

#[test]
fn storage_recovers_from_corrupt_json_by_quarantining() {
    let dir = std::env::temp_dir().join(format!("razer-store-test-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("profiles.json");
    std::fs::write(&file, b"{corrupt json").unwrap();

    let store = ProfileStore::new(&file);
    let outcome = store.load_or_recover();
    assert!(matches!(outcome, ProfileLoadOutcome::Recovered { .. }));
    assert!(dir.join("profiles.json.corrupt").exists());
    assert!(matches!(store.load_or_recover(), ProfileLoadOutcome::Loaded(_)));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn menu_bar_display_mode_formatting() {
    assert_eq!(
        MenuBarDisplayMode::IconBatteryAndDpi.format_label(true, Some(84), false, 1600, "FPS"),
        Some("84% • 1600".into())
    );
    assert_eq!(
        MenuBarDisplayMode::IconAndProfile.format_label(true, Some(84), true, 1600, "VeryLongProfileNameHere"),
        Some("VeryLongProfil… • 84%⚡".into())
    );
    assert_eq!(
        MenuBarDisplayMode::IconAndBattery.format_label(false, Some(84), false, 1600, "FPS"),
        None
    );
}
