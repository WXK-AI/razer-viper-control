use razer_core::*;
use razer_hid_macos::ViperTransportBackend;
use serde::Serialize;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

#[derive(Serialize)]
struct BenchCase {
    name: &'static str,
    iterations: u64,
    total_ns: u128,
    ns_per_op: f64,
    ops_per_sec: f64,
}

#[derive(Serialize)]
struct BenchSuite {
    language: &'static str,
    compiler: &'static str,
    target: &'static str,
    cases: Vec<BenchCase>,
}

fn measure<F: FnMut()>(name: &'static str, iterations: u64, mut f: F) -> BenchCase {
    // Warmup
    for _ in 0..(iterations / 10).max(100) {
        f();
    }
    let start = Instant::now();
    for _ in 0..iterations {
        f();
    }
    let elapsed = start.elapsed().as_nanos();
    let ns_per_op = (elapsed as f64) / (iterations as f64);
    let ops_per_sec = if ns_per_op > 0.0 {
        1_000_000_000.0 / ns_per_op
    } else {
        0.0
    };
    BenchCase {
        name,
        iterations,
        total_ns: elapsed,
        ns_per_op,
        ops_per_sec,
    }
}

fn run_benchmarks(as_json: bool) {
    let stages_xy = [(400u16, 450u16), (800, 900), (1600, 1800), (3200, 3600)];
    let encoded_sample = RazerReport::set_dpi_stages_xy(2, &stages_xy).unwrap().to_bytes();

    let mut cur_state = DeviceState::default();
    cur_state.is_connected = true;
    cur_state.dpi_x = Some(800);
    cur_state.dpi_y = Some(800);
    cur_state.dpi_stages = vec![400, 800, 1600];
    cur_state.dpi_stages_y = vec![400, 800, 1600];
    cur_state.active_dpi_stage = Some(2);
    cur_state.polling_rate_hz = Some(500);

    let mut target_profile = MouseProfile::new("Competitive", vec![400, 800, 1600, 3200], 3, 1000);
    target_profile.dpi_stages_y = Some(vec![450, 900, 1800, 3600]);
    let wheel_cur = HardwareWheelSettings::default();
    let wheel_cap = WheelHardwareCapability::default();

    let mut remap_map = BTreeMap::new();
    remap_map.insert(
        PhysicalControl::SideButton1,
        ButtonAction::MouseButton(MouseButtonTarget::Right),
    );
    remap_map.insert(
        PhysicalControl::SideButton2,
        ButtonAction::KeyboardShortcut(ShortcutPreset::MACOS_PRESETS[0].shortcut),
    );
    let mut remap_session = ButtonRemapSession::default();

    let mut v_line = ScrollDeltaScaler::default();
    let mut v_point = ScrollDeltaScaler::default();
    let mut h_line = ScrollDeltaScaler::default();
    let mut h_point = ScrollDeltaScaler::default();
    let mut nh_line = ScrollDeltaScaler::default();
    let mut nh_point = ScrollDeltaScaler::default();

    let profile_bundle = ProfileStore::default_bundle();
    let profile_json = ProfilePortability::export_bundle_json(&profile_bundle).unwrap();

    let mut battery_store = BatteryHistoryStore::new(60, 0);
    let mut ts = 1000i64;

    let cases = vec![
        measure("report_encode_dpi_stages_xy_crc", 500_000, || {
            let rep = RazerReport::set_dpi_stages_xy(black_box(2), black_box(&stages_xy)).unwrap();
            black_box(rep.to_bytes());
        }),
        measure("report_decode_dpi_stages_xy", 1_000_000, || {
            let rep = RazerReport::from_bytes(black_box(&encoded_sample)).unwrap();
            black_box(rep.decode_dpi_stages().unwrap());
        }),
        measure("hardware_apply_diff_plan", 2_000_000, || {
            let plan = HardwareProfileApplier::plan(
                black_box(&cur_state),
                black_box(&target_profile),
                black_box(&wheel_cur),
                black_box(wheel_cap),
            );
            black_box(plan);
        }),
        measure("remapper_button_dispatch_hotpath", 2_000_000, || {
            let d = remap_session.handle(
                black_box(PhysicalControl::SideButton1),
                ButtonEventKind::Down,
                &remap_map,
            );
            black_box(d);
            let u = remap_session.handle(
                black_box(PhysicalControl::SideButton1),
                ButtonEventKind::Up,
                &remap_map,
            );
            black_box(u);
        }),
        measure("remapper_scroll_scale_hotpath", 5_000_000, || {
            let pair = scale_passthrough_scroll(
                black_box(ScrollAxisValues {
                    line: 1,
                    point: 12,
                    fixed_pt: 0.75,
                }),
                black_box(ScrollAxisValues::default()),
                &mut v_line,
                &mut v_point,
                &mut h_line,
                &mut h_point,
                &mut nh_line,
                &mut nh_point,
                1.35,
                false,
                true,
            );
            black_box(pair);
        }),
        measure("profile_safety_validate", 500_000, || {
            black_box(ProfileSafetyValidator::validate_profile(black_box(&target_profile)).unwrap());
        }),
        measure("profile_json_roundtrip", 50_000, || {
            let res = ProfilePortability::import_bundle(
                black_box(profile_json.as_bytes()),
                &profile_bundle,
                ProfileImportMode::ReplaceAll,
            )
            .unwrap();
            black_box(res);
        }),
        measure("battery_history_record_and_estimate", 1_000_000, || {
            ts += 60;
            battery_store.record(black_box((ts % 100) as u8), false, ts);
            black_box(battery_store.estimated_drain_per_hour());
        }),
    ];

    let suite = BenchSuite {
        language: "Rust (edition 2024)",
        compiler: "rustc 1.100.0 (--release)",
        target: std::env::consts::ARCH,
        cases,
    };

    if as_json {
        println!("{}", serde_json::to_string_pretty(&suite).unwrap());
    } else {
        for c in &suite.cases {
            println!(
                "{:<38} {:>9.2} ns/op   {:>12.0} ops/sec",
                c.name, c.ns_per_op, c.ops_per_sec
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("bench") => {
            let as_json = args.iter().any(|a| a == "--json");
            run_benchmarks(as_json);
        }
        Some("status") | None => {
            let backend = ViperTransportBackend::new_simulator();
            let client = backend.command_client();
            let state = client.read_state().expect("read_state");
            println!(
                "{} | connected={} | battery={:?}% | dpi={:?}x{:?} | polling={:?} Hz",
                DeviceDescriptor::PRODUCT_NAME,
                state.is_connected,
                state.battery_percent,
                state.dpi_x,
                state.dpi_y,
                state.polling_rate_hz
            );
        }
        Some(other) => {
            eprintln!("Usage: razer-probe [status | bench [--json]] (unknown: {other})");
            std::process::exit(2);
        }
    }
}
