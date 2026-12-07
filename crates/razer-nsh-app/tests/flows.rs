use nsh_core::{geometry::Size, prelude::px};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{DialogAnswer, Headless};
use serde::Serialize;
use std::time::Instant;

fn start() -> Headless {
    let mut cfg = EngineConfig::new(Root::of::<razer_nsh_app::App>());
    cfg.viewport = Size::new(px(1040.0), px(700.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Battery Health").unwrap();
    app
}

#[test]
fn nsh_navigation_dpi_and_reset_dialog_flows() {
    let mut app = start();

    // Navigate to Performance and switch polling + X/Y DPI switch
    app.press("Performance").unwrap();
    app.wait_for("Wireless / USB Polling Rate").unwrap();
    app.press("500 Hz").unwrap();
    app.wait_for("500 Hz").unwrap();
    app.press("role:switch").unwrap();

    // Navigate to Buttons and remap Side Button 4
    app.press("Buttons").unwrap();
    app.wait_for("Select Physical Viper V3 Control").unwrap();
    app.press("Back (⌘[)").unwrap();

    // Navigate to Profiles and test destructive Reset Controls alert dialog
    app.press("Profiles").unwrap();
    app.wait_for("Presets & Safe Recovery").unwrap();
    app.on_dialog(|dialog| {
        assert_eq!(dialog.title.as_deref(), Some("Reset Active Profile?"));
        DialogAnswer::Press("Reset".to_owned())
    });
    app.press("Reset Controls").unwrap();
    app.wait_for("Profile controls reset to defaults").unwrap();

    // Toggle Compact Popover view and back
    app.press("Compact Popover").unwrap();
    app.wait_for("Viper V3 HS Popover").unwrap();
    app.press("Full Control Center").unwrap();
    app.wait_for("Profiles").unwrap();
}

#[derive(Serialize)]
struct NshBenchCase {
    name: &'static str,
    iterations: usize,
    p50_us: f64,
    p95_us: f64,
    max_us: f64,
}

#[test]
fn nsh_headless_reactive_ui_benchmark() {
    let mut app = start();

    let mut stage_times = Vec::with_capacity(60);
    for i in 0..60usize {
        let (label, expect_hud) = match i % 3 {
            0 => ("S1: 400", "Stage 1: 400 DPI"),
            1 => ("S2: 800", "Stage 2: 800 DPI"),
            _ => ("S3: 1600", "Stage 3: 1600 DPI"),
        };
        let t0 = Instant::now();
        app.press(label).unwrap();
        app.wait_for(expect_hud).unwrap();
        stage_times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    stage_times.sort_by(|a, b| a.total_cmp(b));

    let sections = ["Overview", "Performance", "Buttons", "Wheel", "Profiles", "Diagnostics"];
    let expected = [
        "Battery Health",
        "Wireless / USB Polling Rate",
        "Select Physical Viper V3 Control",
        "Hardware Wheel Mode",
        "Presets & Safe Recovery",
        "Last 90-Byte Wire HID Packet",
    ];
    let mut nav_times = Vec::with_capacity(30);
    for i in 0..30usize {
        let idx = i % sections.len();
        let t0 = Instant::now();
        app.press(sections[idx]).unwrap();
        app.wait_for(expected[idx]).unwrap();
        nav_times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    nav_times.sort_by(|a, b| a.total_cmp(b));

    let summary = vec![
        NshBenchCase {
            name: "nsh_reactive_dpi_stage_press_and_commit",
            iterations: stage_times.len(),
            p50_us: stage_times[stage_times.len() / 2],
            p95_us: stage_times[(stage_times.len() * 95 / 100).min(stage_times.len() - 1)],
            max_us: *stage_times.last().unwrap_or(&0.0),
        },
        NshBenchCase {
            name: "nsh_tab_rotation_and_reconcile",
            iterations: nav_times.len(),
            p50_us: nav_times[nav_times.len() / 2],
            p95_us: nav_times[(nav_times.len() * 95 / 100).min(nav_times.len() - 1)],
            max_us: *nav_times.last().unwrap_or(&0.0),
        },
    ];
    println!("NSH_BENCH_JSON:{}", serde_json::to_string(&summary).unwrap());
}
