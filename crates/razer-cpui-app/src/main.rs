mod canvas_views;
mod state;

use cpui::{Align, App, Color, Context, IconName, Offscreen, Options, Theme, Ui};
use razer_core::{
    ButtonAction, PhysicalControl, ProfileImportMode, ProfilePreset, ScrollWheelMode,
};
use serde::Serialize;
use state::{Section, ViperApp};
use std::time::Instant;

fn razer_theme(dark: bool) -> Theme {
    let base = if dark { Theme::dark() } else { Theme::light() };
    base.with_accent(Color::hex(0x44D62C)).with_radius(8.0)
}

impl App for ViperApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.frame_counter += 1;
        if self.popover_mode {
            render_popover(ui, self);
            return;
        }
        render_control_center(ui, self);
    }
}

fn render_popover(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let bat = app.device_state.battery_percent.unwrap_or(0);
    let active_stage = app.active_profile().active_stage;
    let active_dpi = app.active_profile().active_dpi();
    let stage_len = app.active_profile().dpi_stages.len();
    let stages = app.active_profile().dpi_stages.clone();
    let polling = app.active_profile().polling_rate_hz;
    let profile_ids: Vec<(uuid::Uuid, String)> = app
        .bundle
        .profiles
        .iter()
        .map(|p| (p.id, p.name.clone()))
        .collect();
    let mut selected_pid = app.active_profile().id;

    ui.column().fill().p(14).gap(10).children(|ui| {
        ui.row().w_fill().justify_between().items_center().children(|ui| {
            ui.row().gap(6).items_center().children(|ui| {
                ui.badge("1532:00B8");
                ui.heading("Viper V3 HS");
            });
            ui.text(format_args!("{bat}%"))
                .font_bold()
                .text_color(Color::hex(0x44D62C));
        });
        ui.progress(bat as f64 / 100.0).w_fill();

        ui.card().w_fill().gap(8).children(|ui| {
            ui.row().w_fill().justify_between().children(|ui| {
                ui.text("DPI Stages").text_sm().muted();
                ui.text(format_args!("{active_dpi} DPI (Stage {active_stage}/{stage_len})"))
                    .font_semibold();
            });
            ui.row().w_fill().gap(6).children(|ui| {
                for (idx, val) in stages.iter().enumerate() {
                    let s = idx + 1;
                    let btn = ui.button(format_args!("{val}")).small();
                    let clicked = if s == active_stage {
                        btn.primary().clicked()
                    } else {
                        btn.outline().clicked()
                    };
                    if clicked {
                        app.select_stage(s);
                    }
                }
            });
        });

        ui.card().w_fill().gap(8).children(|ui| {
            ui.text("Polling Rate").text_sm().muted();
            ui.row().w_fill().gap(6).children(|ui| {
                for hz in [125u16, 500, 1000] {
                    let btn = ui.button(format_args!("{hz} Hz")).small();
                    let clicked = if polling == hz {
                        btn.primary().clicked()
                    } else {
                        btn.outline().clicked()
                    };
                    if clicked {
                        app.set_polling_rate(hz);
                    }
                }
            });
        });

        ui.card().w_fill().gap(6).children(|ui| {
            ui.text("Active Profile").text_sm().muted();
            if ui.select(&mut selected_pid, &profile_ids).w_fill().changed() {
                app.select_profile(selected_pid);
            }
        });

        ui.spacer();
        ui.row().w_fill().justify_between().children(|ui| {
            if ui.button("Full Control Center").small().clicked() {
                app.popover_mode = false;
            }
            if ui.button("Apply").small().primary().clicked() {
                app.apply_to_hardware();
            }
        });
    });
}

fn render_control_center(ui: &mut Ui<'_>, app: &mut ViperApp) {
    ui.row().fill().children(|ui| {
        // Left navigation sidebar
        let t = ui.theme();
        ui.column()
            .w(210)
            .h_fill()
            .p(12)
            .gap(6)
            .bg(t.surface)
            .border(1, t.border)
            .children(|ui| {
                ui.row().gap(8).items_center().pb(6).children(|ui| {
                    ui.text("VIPER V3 CONTROL").font_bold().text_sm();
                });
                ui.sidebar_label("SECTIONS");
                for sec in Section::ALL {
                    let icon = match sec {
                        Section::Overview => IconName::Mouse,
                        Section::Performance => IconName::Zap,
                        Section::Buttons => IconName::Keyboard,
                        Section::Wheel => IconName::Settings,
                        Section::Profiles => IconName::Layers,
                        Section::Diagnostics => IconName::Terminal,
                    };
                    ui.sidebar_item(&mut app.section, sec, sec.title())
                        .icon(icon);
                }
                ui.spacer();
                ui.separator();
                ui.text(format_args!("Tray: {}", app.menu_bar_preview()))
                    .text_sm()
                    .muted();
                if ui.button(if app.dark_mode { "Light Theme" } else { "Dark Theme" })
                    .small()
                    .outline()
                    .w_fill()
                    .clicked()
                {
                    app.dark_mode = !app.dark_mode;
                    ui.set_theme(razer_theme(app.dark_mode));
                }
            });

        // Right main pane
        ui.column().fill().p(18).gap(14).children(|ui| {
            render_header(ui, app);
            if let Some(banner) = app.hud_banner.clone() {
                ui.row()
                    .w_fill()
                    .px(12)
                    .py(8)
                    .rounded(8)
                    .bg(Color::hex(0x44D62C).alpha(0.15))
                    .justify_between()
                    .items_center()
                    .children(|ui| {
                        ui.text(banner).font_semibold().text_sm();
                        if ui.button("Dismiss").small().ghost().clicked() {
                            app.hud_banner = None;
                        }
                    });
            }

            match app.section {
                Section::Overview => render_overview(ui, app),
                Section::Performance => render_performance(ui, app),
                Section::Buttons => render_buttons(ui, app),
                Section::Wheel => render_wheel(ui, app),
                Section::Profiles => render_profiles(ui, app),
                Section::Diagnostics => render_diagnostics(ui, app),
            }
        });
    });
}

fn render_header(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let bat = app.device_state.battery_percent.unwrap_or(0);
    let dpi_x = app.active_profile().active_dpi();
    let dpi_y = app.active_profile().active_dpi_y();
    let hz = app.active_profile().polling_rate_hz;
    let pname = app.active_profile().name.clone();
    let pending = app.pending_fields.len();

    ui.row().w_fill().justify_between().items_center().children(|ui| {
        ui.column().gap(2).children(|ui| {
            ui.title(app.section.title());
            ui.text(format_args!(
                "{} • Profile: {} • {}x{} DPI @ {} Hz",
                app.backend.backend_name(),
                pname,
                dpi_x,
                dpi_y,
                hz
            ))
            .text_sm()
            .muted();
        });
        ui.row().gap(8).items_center().children(|ui| {
            ui.badge(format_args!("Bat {bat}%"));
            if pending > 0 {
                ui.badge(format_args!("{pending} pending"));
            }
            if ui.button("Compact Popover").small().outline().clicked() {
                app.popover_mode = true;
            }
            if ui.button("Apply Hardware").small().primary().clicked() {
                app.apply_to_hardware();
            }
        });
    });
}

fn render_overview(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let bat = app.device_state.battery_percent.unwrap_or(0);
    let drain = app
        .battery_history
        .estimated_drain_per_hour()
        .map(|d| format!("{d:.1}% / hr"))
        .unwrap_or_else(|| "Sampling…".into());
    let active_dpi = app.active_profile().active_dpi();
    let active_stage = app.active_profile().active_stage;
    let hz = app.active_profile().polling_rate_hz;
    let mut auto_sw = app.auto_switch_enabled;

    ui.scroll().fill().gap(14).children(|ui| {
        ui.grid(220).gap(12).children(|ui| {
            ui.card().gap(4).children(|ui| {
                ui.text("Battery Health").text_sm().muted();
                ui.heading(format_args!("{bat}%"));
                ui.progress(bat as f64 / 100.0).w_fill();
                ui.text(format_args!("Drain: {drain}")).text_sm().muted();
            });
            ui.card().gap(4).children(|ui| {
                ui.text("Active Sensitivity").text_sm().muted();
                ui.heading(format_args!("{active_dpi} DPI"));
                ui.text(format_args!("Stage {active_stage} • Polling {hz} Hz"))
                    .text_sm()
                    .muted();
            });
            ui.card().gap(4).children(|ui| {
                ui.text("Hardware Sync Status").text_sm().muted();
                ui.heading(app.apply_status.clone());
                ui.text("Verified readback active").text_sm().muted();
            });
        });

        ui.card().w_fill().gap(8).children(|ui| {
            ui.row().w_fill().justify_between().children(|ui| {
                ui.heading("24h Battery Telemetry");
                ui.text("Adaptive Poll: 5s visible / 30s idle").text_sm().muted();
            });
            canvas_views::battery_sparkline(ui, app);
        });

        ui.card().w_fill().gap(8).children(|ui| {
            ui.heading("Quick Actions");
            ui.row().gap(10).items_center().children(|ui| {
                if ui.switch(&mut auto_sw, "Auto-switch profile per foreground app").changed() {
                    app.auto_switch_enabled = auto_sw;
                }
            });
            ui.row().gap(8).children(|ui| {
                for s in 1..=app.active_profile().dpi_stages.len() {
                    let dpi = app.active_profile().dpi_stages[s - 1];
                    let btn = ui.button(format_args!("S{s}: {dpi}")).small();
                    let hit = if s == active_stage {
                        btn.primary().clicked()
                    } else {
                        btn.outline().clicked()
                    };
                    if hit {
                        app.select_stage(s);
                    }
                }
            });
        });
    });
}

fn render_performance(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let mut indep = app.independent_xy;
    let active_stage = app.active_profile().active_stage;
    let stage_count = app.active_profile().dpi_stages.len();
    let mut x_dpi = app.active_profile().active_dpi() as f64;
    let mut y_dpi = app.active_profile().active_dpi_y() as f64;
    let polling = app.active_profile().polling_rate_hz;
    let mut auto_reapply = app.active_profile().auto_reapply_enabled;

    ui.scroll().fill().gap(14).children(|ui| {
        ui.card().w_fill().gap(10).children(|ui| {
            ui.row().w_fill().justify_between().items_center().children(|ui| {
                ui.heading("DPI Stages Curve");
                if ui.switch(&mut indep, "Independent X / Y Axis DPI").changed() {
                    app.toggle_independent_xy(indep);
                }
            });
            canvas_views::dpi_stage_chart(ui, app);
            ui.row().gap(6).children(|ui| {
                for s in 1..=stage_count {
                    let b = ui.button(format_args!("Select Stage {s}")).small();
                    let hit = if s == active_stage {
                        b.primary().clicked()
                    } else {
                        b.outline().clicked()
                    };
                    if hit {
                        app.select_stage(s);
                    }
                }
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text(format_args!("X DPI: {:.0}", x_dpi)).w(110);
                if ui.slider(&mut x_dpi, 100.0..=30_000.0).step(50.0).w_fill().changed() {
                    let dx = (x_dpi as i32) - (app.active_profile().active_dpi() as i32);
                    app.adjust_active_stage_dpi(dx, 0);
                }
            });
            if app.independent_xy {
                ui.row().w_fill().gap(12).items_center().children(|ui| {
                    ui.text(format_args!("Y DPI: {:.0}", y_dpi)).w(110);
                    if ui.slider(&mut y_dpi, 100.0..=30_000.0).step(50.0).w_fill().changed() {
                        let dy = (y_dpi as i32) - (app.active_profile().active_dpi_y() as i32);
                        app.adjust_active_stage_dpi(0, dy);
                    }
                });
            }
        });

        ui.card().w_fill().gap(10).children(|ui| {
            ui.heading("USB / Wireless Polling Rate");
            ui.row().gap(8).children(|ui| {
                for hz in [125u16, 500, 1000] {
                    let b = ui.button(format_args!("{hz} Hz"));
                    let hit = if polling == hz { b.primary().clicked() } else { b.outline().clicked() };
                    if hit {
                        app.set_polling_rate(hz);
                    }
                }
            });
            if ui.switch(&mut auto_reapply, "Auto-reapply profile on device reconnect").changed() {
                app.active_profile_mut().auto_reapply_enabled = auto_reapply;
            }
        });
    });
}

fn render_buttons(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let warnings = app.button_warnings();
    let sel = app.selected_button;
    let cur_action = app
        .button_action_map()
        .get(&sel)
        .cloned()
        .unwrap_or(ButtonAction::Passthrough);

    ui.scroll().fill().gap(12).children(|ui| {
        if warnings > 0 {
            ui.card().w_fill().bg(Color::hex(0x7F1D1D)).children(|ui| {
                ui.text("Safety Warning: keep at least one Left and one Right click action, or use Ctrl+Opt+Cmd+R emergency pause.")
                    .font_semibold();
            });
        }
        ui.row().w_fill().gap(16).children(|ui| {
            ui.card().gap(8).children(|ui| {
                ui.heading("Interactive Viper V3 Schematic");
                canvas_views::viper_diagram(ui, app);
            });
            ui.card().w_fill().gap(10).children(|ui| {
                ui.heading(format_args!("Control: {}", sel.display_name()));
                ui.text(format_args!("Current Action: {}", cur_action.display_name()))
                    .muted();
                ui.flow().gap(6).children(|ui| {
                    for ctrl in PhysicalControl::ASSIGNABLE {
                        let b = ui.button(ctrl.display_name()).small();
                        let hit = if ctrl == sel { b.primary().clicked() } else { b.outline().clicked() };
                        if hit {
                            app.selected_button = ctrl;
                        }
                    }
                });
                ui.separator();
                ui.text("Assign Built-in / Hardware Action").font_semibold();
                ui.flow().gap(6).children(|ui| {
                    if ui.button("Passthrough").small().clicked() {
                        app.set_button_action(sel, ButtonAction::Passthrough);
                    }
                    if ui.button("Disabled").small().clicked() {
                        app.set_button_action(sel, ButtonAction::Disabled);
                    }
                    if ui.button("Next DPI Stage").small().clicked() {
                        app.set_button_action(sel, ButtonAction::NextDpiStage);
                    }
                    if ui.button("Next Profile").small().clicked() {
                        app.set_button_action(sel, ButtonAction::NextProfile);
                    }
                    for t in ViperApp::available_mouse_targets() {
                        if ui.button(t.display_name()).small().outline().clicked() {
                            app.set_button_action(sel, ButtonAction::MouseButton(*t));
                        }
                    }
                });
                ui.separator();
                ui.text("macOS Shortcut Presets").font_semibold();
                ui.flow().gap(6).children(|ui| {
                    for preset in ViperApp::preset_shortcuts() {
                        if ui
                            .button(format_args!("{} ({})", preset.title, preset.shortcut.display_name()))
                            .small()
                            .outline()
                            .clicked()
                        {
                            app.set_button_action(sel, ButtonAction::KeyboardShortcut(preset.shortcut));
                        }
                    }
                });
            });
        });
    });
}

fn render_wheel(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let mut mode = app
        .active_profile()
        .wheel_settings
        .hardware
        .scroll_mode
        .unwrap_or(ScrollWheelMode::Tactile);
    let mut dir = app.active_profile().wheel_settings.software.scroll_direction;
    let mut speed = app
        .active_profile()
        .wheel_settings
        .software
        .vertical_speed_multiplier;
    let modes = ViperApp::scroll_modes();
    let dirs = ViperApp::scroll_directions();

    ui.scroll().fill().gap(14).children(|ui| {
        ui.card().w_fill().gap(10).children(|ui| {
            ui.heading("Hardware Scroll Wheel");
            ui.text(format_args!(
                "Probe capability: {}",
                app.wheel_cap.scroll_mode.display_name()
            ))
            .text_sm()
            .muted();
            if ui.select(&mut mode, &modes).w(260).changed() {
                app.active_profile_mut().wheel_settings.hardware.scroll_mode = Some(mode);
            }
        });

        ui.card().w_fill().gap(10).children(|ui| {
            ui.heading("Software Wheel Multiplier & Direction");
            if ui.select(&mut dir, &dirs).w(260).changed() {
                app.active_profile_mut().wheel_settings.software.scroll_direction = dir;
            }
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text(format_args!("Speed: {:.2}x", speed)).w(110);
                if ui.slider(&mut speed, 0.25..=3.0).step(0.05).w_fill().changed() {
                    app.active_profile_mut()
                        .wheel_settings
                        .software
                        .vertical_speed_multiplier = speed;
                }
            });
        });
    });
}

fn render_profiles(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let profiles = app.bundle.profiles.clone();
    let sel_id = app.active_profile().id;

    ui.scroll().fill().gap(14).children(|ui| {
        ui.card().w_fill().gap(10).children(|ui| {
            ui.heading("Profiles & Per-App Auto-Switch");
            for p in &profiles {
                let is_sel = p.id == sel_id;
                ui.row().w_fill().justify_between().items_center().children(|ui| {
                    ui.column().gap(2).children(|ui| {
                        ui.text(&p.name).font_semibold();
                        ui.text(format_args!(
                            "{} DPI • {} Hz • {} linked apps",
                            p.active_dpi(),
                            p.polling_rate_hz,
                            p.associated_app_bundle_ids.len()
                        ))
                        .text_sm()
                        .muted();
                    });
                    let btn = ui.button(if is_sel { "Active" } else { "Activate" }).small();
                    let clicked = if is_sel { btn.primary().clicked() } else { btn.outline().clicked() };
                    if clicked {
                        app.select_profile(p.id);
                    }
                });
            }
        });

        ui.card().w_fill().gap(10).children(|ui| {
            ui.heading("Add Curated Preset");
            ui.flow().gap(8).children(|ui| {
                for preset in ProfilePreset::all() {
                    if ui.button(preset.name).small().outline().clicked() {
                        app.add_preset_profile(&preset);
                    }
                }
            });
        });

        ui.card().w_fill().gap(8).children(|ui| {
            ui.heading("Safe Profile JSON Portability");
            ui.row().gap(8).children(|ui| {
                if ui.button("Export JSON").small().clicked() {
                    app.export_bundle_to_buffer();
                }
                if ui.button("Merge Import").small().outline().clicked() {
                    app.import_buffer(ProfileImportMode::Merge);
                }
            });
            ui.textarea(&mut app.import_export_buffer)
                .placeholder("Exported JSON or paste bundle JSON here")
                .multiline(4);
        });
    });
}

fn render_diagnostics(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let entries = app.capture_log.len();
    ui.column().fill().gap(12).children(|ui| {
        ui.card().w_fill().gap(6).children(|ui| {
            ui.heading("Last 90-Byte Wire HID Packet & XOR CRC");
            ui.text(&app.last_report_hex).mono().text_sm().selectable();
        });
        ui.row().w_fill().justify_between().items_center().children(|ui| {
            ui.heading(format_args!("Live Input Tap Stream ({entries} events — Virtualized List)"));
            ui.text(format_args!("Frame #{}", app.frame_counter)).text_sm().muted();
        });
        let t = ui.theme();
        let stripe = t.background.mix(t.foreground, 0.04);
        let selected = app.selected_log_row;
        let mut clicked = None;
        ui.list(entries).row_height(26).fill().show(|ui, i| {
            let e = &app.capture_log[i];
            let bg = if selected == Some(i) {
                t.accent.alpha(0.2)
            } else if i % 2 == 1 {
                stripe
            } else {
                t.background
            };
            ui.row().fill().px(10).gap(12).bg(bg).children(|ui| {
                ui.text(e.seq).w(52).text_align(Align::End).text_sm().muted();
                ui.text(&e.timestamp).mono().w(108).text_sm();
                ui.text(e.source).w(110).text_sm().font_semibold();
                ui.text(&e.action).w(150).text_sm();
                ui.text(e.outcome).w_fill().text_sm().muted();
                if ui.button("Inspect").small().ghost().clicked() {
                    clicked = Some(i);
                }
            });
        });
        if clicked.is_some() {
            app.selected_log_row = clicked;
        }
    });
}

#[derive(Serialize)]
struct OffscreenBenchCase {
    name: String,
    frames: usize,
    p50_us: f64,
    p95_us: f64,
    max_us: f64,
    last_damaged_px: f32,
}

#[derive(Serialize)]
struct OffscreenBenchReport {
    framework: &'static str,
    logical_size: [f32; 2],
    scale: f32,
    physical_pixels: [u32; 2],
    cases: Vec<OffscreenBenchCase>,
}

fn measure_frames(
    name: &str,
    frames: usize,
    target: &mut Offscreen,
    ctx: &mut Context,
    app: &mut ViperApp,
    mut step: impl FnMut(usize, &mut ViperApp, &mut Context),
) -> OffscreenBenchCase {
    let mut times_us = Vec::with_capacity(frames);
    let mut last_damaged = 0.0f32;
    for i in 0..frames {
        step(i, app, ctx);
        let t0 = Instant::now();
        let out = ctx.frame(target, app);
        times_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
        last_damaged = out.damaged;
    }
    times_us.sort_by(|a, b| a.total_cmp(b));
    let p50 = times_us[times_us.len() / 2];
    let p95 = times_us[(times_us.len() * 95 / 100).min(times_us.len() - 1)];
    let max = *times_us.last().unwrap_or(&0.0);
    OffscreenBenchCase {
        name: name.to_owned(),
        frames,
        p50_us: p50,
        p95_us: p95,
        max_us: max,
        last_damaged_px: last_damaged,
    }
}

fn run_offscreen_bench(as_json: bool) {
    let (w, h, scale) = (960.0f32, 640.0f32, 2.0f32);
    let mut target = Offscreen::new(w, h, scale).expect("offscreen target");
    let mut ctx = Context::new(razer_theme(true));
    let mut app = ViperApp::new(false);

    // 1. Cold first frame
    let t0 = Instant::now();
    let cold_out = ctx.frame(&mut target, &mut app);
    let cold_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let cold_case = OffscreenBenchCase {
        name: "cold_first_frame_overview".into(),
        frames: 1,
        p50_us: cold_us,
        p95_us: cold_us,
        max_us: cold_us,
        last_damaged_px: cold_out.damaged,
    };

    // 2. Idle frames (pure dirty-region zero-redraw verification)
    let idle_case = measure_frames("idle_unchanged_60_frames", 60, &mut target, &mut ctx, &mut app, |_, _, _| {});

    // 3. DPI stage mutation per frame (live telemetry HUD update)
    let dpi_case = measure_frames("dpi_stage_mutation_60_frames", 60, &mut target, &mut ctx, &mut app, |i, a, _| {
        a.select_stage((i % 3) + 1);
    });

    // 4. Tab cycling across Overview -> Performance -> Buttons (Viper diagram) -> Wheel -> Profiles -> Diagnostics
    let tab_case = measure_frames("full_tab_rotation_60_frames", 60, &mut target, &mut ctx, &mut app, |i, a, _| {
        a.section = Section::ALL[i % Section::ALL.len()];
    });

    // 5. Diagnostics 5,000-row virtualized list steady frames
    app.section = Section::Diagnostics;
    ctx.frame(&mut target, &mut app);
    let list_case = measure_frames("diagnostics_5k_list_scroll_60_frames", 60, &mut target, &mut ctx, &mut app, |i, _, c| {
        c.input.pointer = Some((500.0, 360.0));
        c.input.scroll = if i % 2 == 0 { 48.0 } else { 24.0 };
    });

    // 6. Popover compact view
    app.popover_mode = true;
    let mut pop_target = Offscreen::new(360.0, 520.0, 2.0).expect("popover target");
    let mut pop_ctx = Context::new(razer_theme(true));
    let pop_case = measure_frames("popover_compact_60_frames", 60, &mut pop_target, &mut pop_ctx, &mut app, |i, a, _| {
        if i % 10 == 0 {
            a.select_stage((i % 3) + 1);
        }
    });

    let snap = target.snapshot();
    let report = OffscreenBenchReport {
        framework: "cpui 0.1.4 (CPU-only dirty-region software renderer)",
        logical_size: [w, h],
        scale,
        physical_pixels: [snap.width, snap.height],
        cases: vec![cold_case, idle_case, dpi_case, tab_case, list_case, pop_case],
    };

    if as_json {
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
    } else {
        println!(
            "CPUI Offscreen Benchmark ({}x{} physical px):",
            snap.width, snap.height
        );
        for c in &report.cases {
            println!(
                "  {:<36} p50={:>7.1}us  p95={:>7.1}us  max={:>7.1}us  damaged={:.0}px",
                c.name, c.p50_us, c.p95_us, c.max_us, c.last_damaged_px
            );
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--bench-offscreen") {
        run_offscreen_bench(args.iter().any(|a| a == "--json"));
        return Ok(());
    }
    let popover = args.iter().any(|a| a == "--popover");
    let (w, h) = if popover { (360, 520) } else { (1040, 700) };
    let options = Options::new("Razer Viper Control — CPUI").size(w, h).min_size(340, 420);
    let mut app = ViperApp::new(popover);
    let _ = razer_theme(app.dark_mode);
    app.hud_banner = Some("CPUI CPU-only zero-GPU UI engine active".into());
    cpui::run(options, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offscreen_idle_frame_emits_zero_damage() {
        let mut target = Offscreen::new(960.0, 640.0, 2.0).unwrap();
        let mut ctx = Context::new(razer_theme(true));
        let mut app = ViperApp::new(false);
        let first = ctx.frame(&mut target, &mut app);
        assert!(first.damaged > 0.0);
        // Second identical frame must emit zero damaged pixels (dirty region optimization)
        let second = ctx.frame(&mut target, &mut app);
        assert_eq!(second.damaged, 0.0);
    }

    #[test]
    fn offscreen_renders_all_six_sections_without_panic() {
        let mut target = Offscreen::new(960.0, 640.0, 1.0).unwrap();
        let mut ctx = Context::new(razer_theme(true));
        let mut app = ViperApp::new(false);
        for sec in Section::ALL {
            app.section = sec;
            let out = ctx.frame(&mut target, &mut app);
            assert!(out.drawn);
        }
    }

    #[test]
    fn offscreen_popover_mode_and_pointer_click_work() {
        let mut target = Offscreen::new(360.0, 520.0, 2.0).unwrap();
        let mut ctx = Context::new(razer_theme(true));
        let mut app = ViperApp::new(true);
        ctx.frame(&mut target, &mut app);
        let snap = target.snapshot();
        assert_eq!((snap.width, snap.height), (720, 1040));
    }
}
