pub mod store;

use nsh_base::{alert_dialog, button, progress, slider, switch, theme, SliderValue};
use nsh_core::{
    desktop::{MenuRole, TrayTitleRun},
    element::{
        desktop::{
            popup_menu, quit, register_global_shortcut, set_launch_at_login, set_tray, tray,
            window as app_window, MenuItem,
        },
        virtual_list, Position,
    },
    prelude::*,
};
use razer_core::{
    ButtonAction, MouseButtonTarget, PhysicalControl, ProfilePreset, ScrollDirection,
    ScrollWheelMode,
};
use store::Section;

#[native_module("razer/nsh")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

const RAZER_GREEN: u32 = 0x44D62C;

fn green() -> Hsla {
    rgb(RAZER_GREEN).into()
}

#[component]
pub fn App() -> impl IntoElement {
    let _ = register_global_shortcut("ctrl+alt+cmd+r", store::toggle_emergency_pause);

    // Live reactive native macOS Menu Bar / Linux StatusNotifier tray binding
    effect(move || {
        let title_text = store::tray_summary();
        let st = store::get_state();
        let dpi = st.active_profile().active_dpi();
        set_tray(
            tray()
                .tooltip(format!("Razer Viper V3 HS — {dpi} DPI"))
                .title([TrayTitleRun::new(title_text.as_str())])
                .menu([
                    MenuItem::new("DPI Stage 1 (800)").on_select(|| store::select_stage(1)),
                    MenuItem::new("DPI Stage 2 (1600)").on_select(|| store::select_stage(2)),
                    MenuItem::new("DPI Stage 3 (3200)").on_select(|| store::select_stage(3)),
                    MenuItem::separator(),
                    MenuItem::new("Toggle Emergency Pause").on_select(store::toggle_emergency_pause),
                    MenuItem::new("Toggle Compact Popover").on_select(store::toggle_popover),
                    MenuItem::separator(),
                    MenuItem::new("Launch at Login")
                        .checked(st.launch_at_login)
                        .on_select(|| {
                            let next = !store::get_state().launch_at_login;
                            let _ = set_launch_at_login(next);
                        }),
                    MenuItem::role(MenuRole::Quit),
                ])
                .on_click(|_| store::toggle_popover()),
        );
    });
    cleanup(|| set_tray(None));

    let content = || {
        view()
            .flex_1()
            .bg(move || theme().background)
            .child(when(
                move || store::get_state().popover_mode,
                popover_view,
            ))
            .child(when(
                move || !store::get_state().popover_mode,
                control_center_view,
            ))
    };

    app_window().id("main").content(content)
}

fn popover_view() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .p(px(16.0))
        .gap(px(10.0))
        .bg(move || theme().background)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text("Viper V3 HS Popover")
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text(move || format!("{}%", st().device_state.battery_percent.unwrap_or(0)))
                        .font_weight(FontWeight::BOLD)
                        .text_color(green),
                ),
        )
        .child(
            progress()
                .value(move || st().device_state.battery_percent.unwrap_or(0) as f32)
                .accessibility_label("Battery level")
                .track_class("h-2 rounded-full bg-muted overflow-hidden")
                .indicator_class("h-2 rounded-full bg-primary"),
        )
        .child(text("DPI Stages").text_sm().text_color(move || theme().muted_foreground))
        .child(
            view().flex_row().gap(px(6.0)).children(
                (1..=3usize).map(|idx| {
                    button()
                        .on_press(move || store::select_stage(idx))
                        .px_3()
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(move || {
                            if st().active_profile().active_stage == idx {
                                green().into()
                            } else {
                                theme().muted
                            }
                        })
                        .child(text(move || {
                            let d = st().active_profile().dpi_stages.get(idx - 1).copied().unwrap_or(800);
                            format!("Stage {idx}: {d}")
                        }))
                }),
            ),
        )
        .child(
            button()
                .on_press(store::toggle_popover)
                .px_3()
                .py_2()
                .border_1()
                .border_color(move || theme().border)
                .rounded(px(6.0))
                .child(text("Full Control Center").text_color(move || theme().foreground)),
        )
}

fn control_center_view() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .flex_row()
        .child(
            view()
                .w(px(210.0))
                .p(px(12.0))
                .gap(px(6.0))
                .bg(move || theme().muted)
                .border_r_1()
                .border_color(move || theme().border)
                .child(
                    text("VIPER V3 • NSH")
                        .font_weight(FontWeight::BOLD)
                        .text_sm()
                        .text_color(green),
                )
                .child(view().flex_col().gap(px(4.0)).children(Section::ALL.into_iter().map(|sec| {
                    button()
                        .selected(move || store::section() == sec)
                        .on_press(move || store::set_section(sec))
                        .px_3()
                        .py_2()
                        .rounded(px(6.0))
                        .bg(move || {
                            if store::section() == sec {
                                theme().background
                            } else {
                                theme().muted
                            }
                        })
                        .child(text(sec.title()).text_color(move || {
                            if store::section() == sec {
                                green().into()
                            } else {
                                theme().foreground
                            }
                        }))
                })))
                .child(view().flex_1())
                .child(
                    text(move || format!("Tray: {}", store::tray_summary()))
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    button()
                        .on_press(|| {
                            let _ = popup_menu(vec![
                                MenuItem::new("Sync Hardware").on_select(|| {}),
                                MenuItem::role(MenuRole::Quit),
                            ]);
                            quit();
                        })
                        .px_3()
                        .py(px(6.0))
                        .border_1()
                        .border_color(move || theme().border)
                        .rounded(px(6.0))
                        .child(text("Quit App").text_sm().text_color(move || theme().muted_foreground)),
                ),
        )
        .child(
            view()
                .flex_1()
                .p(px(18.0))
                .gap(px(12.0))
                .child(header_bar())
                .child(when(
                    move || st().hud_banner.is_some(),
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px_3()
                            .py_2()
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(green)
                            .bg(move || theme().muted)
                            .child(
                                text(move || st().hud_banner.unwrap_or_default())
                                    .font_weight(FontWeight(600))
                                    .text_color(green),
                            )
                            .child(
                                button()
                                    .on_press(store::dismiss_hud)
                                    .px_2()
                                    .py_1()
                                    .child(text("Dismiss").text_sm()),
                            )
                    },
                ))
                .child(section_body()),
        )
}

fn header_bar() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            view()
                .flex_1()
                .gap(px(2.0))
                .child(
                    text(move || store::section().title())
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text(move || {
                        let s = st();
                        let p = s.active_profile();
                        format!(
                            "{} • {} • {}x{} DPI @ {} Hz",
                            s.backend.backend_name(),
                            p.name,
                            p.active_dpi(),
                            p.active_dpi_y(),
                            p.polling_rate_hz
                        )
                    })
                    .text_sm()
                    .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(
                    button()
                        .on_press(store::toggle_popover)
                        .px_3()
                        .py(px(6.0))
                        .border_1()
                        .border_color(move || theme().border)
                        .rounded(px(6.0))
                        .child(text("Compact Popover").text_sm()),
                )
                .child(
                    button()
                        .on_press(|| store::select_stage(store::get_state().active_profile().active_stage))
                        .px_3()
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(green)
                        .child(text("Apply Hardware").text_sm().font_weight(FontWeight(600))),
                ),
        )
}

fn section_body() -> impl IntoElement {
    view()
        .flex_1()
        .child(when(move || store::section() == Section::Overview, overview_section))
        .child(when(move || store::section() == Section::Performance, performance_section))
        .child(when(move || store::section() == Section::Buttons, buttons_section))
        .child(when(move || store::section() == Section::Wheel, wheel_section))
        .child(when(move || store::section() == Section::Profiles, profiles_section))
        .child(when(move || store::section() == Section::Diagnostics, diagnostics_section))
}

fn overview_section() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .gap(px(12.0))
                .child(metric_card("Battery", move || {
                    format!("{}%", st().device_state.battery_percent.unwrap_or(0))
                }))
                .child(metric_card("Sensitivity", move || {
                    let s = st();
                    format!("{}x{} DPI", s.active_profile().active_dpi(), s.active_profile().active_dpi_y())
                }))
                .child(metric_card("Hardware Sync", move || st().apply_status.to_string())),
        )
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(
                    text("Battery Health")
                        .font_weight(FontWeight(600))
                        .text_color(move || theme().foreground),
                )
                .child(
                    progress()
                        .value(move || st().device_state.battery_percent.unwrap_or(0) as f32)
                        .track_class("h-2 rounded-full bg-muted overflow-hidden")
                        .indicator_class("h-2 rounded-full bg-primary"),
                )
                .child(
                    text(move || {
                        let d = st().battery_history.estimated_drain_per_hour().unwrap_or(0.0);
                        format!("Estimated drain: {d:.1}% / hr • Native OS Views (NSH)")
                    })
                    .text_sm()
                    .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Quick DPI Stage").font_weight(FontWeight(600)))
                .child(view().flex_row().gap(px(8.0)).children((1..=3usize).map(|idx| {
                    button()
                        .on_press(move || store::select_stage(idx))
                        .px_3()
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(move || {
                            if st().active_profile().active_stage == idx {
                                green().into()
                            } else {
                                theme().border
                            }
                        })
                        .child(text(move || {
                            let v = st().active_profile().dpi_stages.get(idx - 1).copied().unwrap_or(800);
                            format!("S{idx}: {v}")
                        }))
                }))),
        )
}

fn metric_card(title: &'static str, value: impl Fn() -> String + Copy + 'static) -> impl IntoElement {
    view()
        .flex_1()
        .p(px(14.0))
        .gap(px(4.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
        .child(text(title).text_sm().text_color(move || theme().muted_foreground))
        .child(
            text(move || value())
                .text_xl()
                .font_weight(FontWeight::BOLD)
                .text_color(move || theme().foreground),
        )
}

fn performance_section() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .gap(px(12.0))
        .child(
            view()
                .p(px(14.0))
                .gap(px(10.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(
                    switch()
                        .checked(move || st().independent_xy)
                        .accessibility_label("Independent X/Y Axis DPI")
                        .on_change(|&on: &bool| store::toggle_independent_xy(on))
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .track_class("w-11 rounded-full bg-muted p-0.5")
                        .thumb_class("size-5 rounded-full bg-background")
                        .child(text("Independent X / Y Axis DPI").text_color(move || theme().foreground)),
                )
                .child(
                    text(move || {
                        let s = st();
                        format!("X DPI: {}  •  Y DPI: {}", s.active_profile().active_dpi(), s.active_profile().active_dpi_y())
                    })
                    .font_weight(FontWeight(600)),
                )
                .child(
                    slider()
                        .min(100.0)
                        .max(30_000.0)
                        .step(50.0)
                        .value(move || Some(SliderValue::Single(st().active_profile().active_dpi() as f64)))
                        .accessibility_label("X DPI")
                        .on_change(|v: &SliderValue| {
                            let cur_y = store::get_state().active_profile().active_dpi_y();
                            store::set_xy_dpi(v.start() as u16, cur_y);
                        })
                        .track_class("h-6 justify-center")
                        .indicator_class("h-1.5 rounded-full bg-muted")
                        .range_class("rounded-full bg-primary")
                        .thumb_class("size-4 rounded-full bg-background border border-primary"),
                ),
        )
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Wireless / USB Polling Rate").font_weight(FontWeight(600)))
                .child(view().flex_row().gap(px(8.0)).children([125u16, 500, 1000].into_iter().map(|hz| {
                    button()
                        .on_press(move || store::set_polling_rate(hz))
                        .px_3()
                        .py_2()
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(move || {
                            if st().active_profile().polling_rate_hz == hz {
                                green().into()
                            } else {
                                theme().border
                            }
                        })
                        .child(text(format!("{hz} Hz")))
                }))),
        )
}

fn buttons_section() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .gap(px(12.0))
        .child(when(
            move || store::active_warnings() > 0,
            || {
                view()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(move || theme().destructive)
                    .child(
                        text("Safety warning: Left or Right click is unmapped! Use Ctrl+Opt+Cmd+R to pause.")
                            .text_color(move || theme().destructive),
                    )
            },
        ))
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Select Physical Viper V3 Control").font_weight(FontWeight(600)))
                .child(view().flex_row().gap(px(6.0)).children(PhysicalControl::ASSIGNABLE.into_iter().map(|ctrl| {
                    button()
                        .on_press(move || store::set_selected_button(ctrl))
                        .px_3()
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(move || if st().selected_button == ctrl { green().into() } else { theme().border })
                        .child(text(ctrl.display_name()).text_sm())
                }))),
        )
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(
                    text(move || format!("Assign Action for {}", st().selected_button.display_name()))
                        .font_weight(FontWeight(600)),
                )
                .child(
                    view().flex_row().gap(px(6.0)).children([
                        ("Passthrough", ButtonAction::Passthrough),
                        ("Disabled", ButtonAction::Disabled),
                        ("Next DPI", ButtonAction::NextDpiStage),
                        ("Left Click", ButtonAction::MouseButton(MouseButtonTarget::Left)),
                        ("Back (⌘[)", ButtonAction::KeyboardShortcut(store::macos_shortcuts()[0].shortcut)),
                    ].into_iter().map(|(label, act)| {
                        button()
                            .on_press(move || {
                                let sel = store::get_state().selected_button;
                                store::assign_button(sel, act.clone());
                            })
                            .px_3()
                            .py(px(6.0))
                            .border_1()
                            .border_color(move || theme().border)
                            .rounded(px(6.0))
                            .child(text(label).text_sm())
                    })),
                ),
        )
}

fn wheel_section() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .gap(px(12.0))
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Hardware Wheel Mode").font_weight(FontWeight(600)))
                .child(view().flex_row().gap(px(8.0)).children([
                    (ScrollWheelMode::Tactile, "Tactile"),
                    (ScrollWheelMode::FreeSpin, "Free Spin"),
                ].into_iter().map(|(mode, label)| {
                    button()
                        .on_press(move || store::set_wheel_mode(mode))
                        .px_3()
                        .py_2()
                        .border_1()
                        .border_color(move || {
                            if st().active_profile().wheel_settings.hardware.scroll_mode == Some(mode) {
                                green().into()
                            } else {
                                theme().border
                            }
                        })
                        .rounded(px(6.0))
                        .child(text(label))
                }))),
        )
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Scroll Direction & Speed Multiplier").font_weight(FontWeight(600)))
                .child(view().flex_row().gap(px(8.0)).children([
                    (ScrollDirection::Normal, "Normal"),
                    (ScrollDirection::Inverted, "Natural (Inverted)"),
                ].into_iter().map(|(dir, label)| {
                    button()
                        .on_press(move || store::set_wheel_direction(dir))
                        .px_3()
                        .py_2()
                        .border_1()
                        .border_color(move || {
                            if st().active_profile().wheel_settings.software.scroll_direction == dir {
                                green().into()
                            } else {
                                theme().border
                            }
                        })
                        .rounded(px(6.0))
                        .child(text(label))
                })))
                .child(
                    slider()
                        .min(0.25)
                        .max(3.0)
                        .step(0.05)
                        .value(move || Some(SliderValue::Single(st().active_profile().wheel_settings.software.vertical_speed_multiplier)))
                        .accessibility_label("Scroll Speed Multiplier")
                        .on_change(|v: &SliderValue| store::set_wheel_speed(v.start()))
                        .track_class("h-6 justify-center")
                        .indicator_class("h-1.5 rounded-full bg-muted")
                        .range_class("rounded-full bg-primary")
                        .thumb_class("size-4 rounded-full bg-background border border-primary"),
                ),
        )
}

fn profiles_section() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .gap(px(12.0))
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Profiles").font_weight(FontWeight(600)))
                .child(each(
                    move || st().bundle.profiles,
                    |p| p.id,
                    |p, _| {
                        let pid = p.get_untracked().id;
                        button()
                            .on_press(move || store::select_profile(pid))
                            .flex_row()
                            .justify_between()
                            .p(px(8.0))
                            .border_1()
                            .border_color(move || theme().border)
                            .rounded(px(6.0))
                            .child(text(move || p.get().name))
                            .child(text(move || format!("{} DPI @ {} Hz", p.get().active_dpi(), p.get().polling_rate_hz)))
                    },
                )),
        )
        .child(
            view()
                .p(px(14.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Presets & Safe Recovery").font_weight(FontWeight(600)))
                .child(view().flex_row().gap(px(8.0)).children(ProfilePreset::all().into_iter().map(|pr| {
                    let name = pr.name;
                    button()
                        .on_press(move || store::add_preset(pr.clone()))
                        .px_3()
                        .py(px(6.0))
                        .border_1()
                        .border_color(move || theme().border)
                        .rounded(px(6.0))
                        .child(text(name).text_sm())
                })))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            button()
                                .on_press(store::export_json)
                                .px_3()
                                .py(px(6.0))
                                .border_1()
                                .border_color(move || theme().border)
                                .rounded(px(6.0))
                                .child(text("Export JSON").text_sm()),
                        )
                        .child(
                            button()
                                .on_press(|| {
                                    let answer = alert_dialog()
                                        .title("Reset Active Profile?")
                                        .description("Restores button mappings and wheel settings to defaults.")
                                        .cancel("cancel", "Cancel")
                                        .destructive("reset", "Reset")
                                        .show();
                                    spawn(async move {
                                        if answer.await.is_ok_and(|a| a.action.as_deref() == Some("reset")) {
                                            store::reset_active_profile();
                                        }
                                    });
                                })
                                .px_3()
                                .py(px(6.0))
                                .border_1()
                                .border_color(move || theme().destructive)
                                .rounded(px(6.0))
                                .child(text("Reset Controls").text_sm().text_color(move || theme().destructive)),
                        ),
                ),
        )
}

fn diagnostics_section() -> impl IntoElement {
    let st = move || store::get_state();
    view()
        .flex_1()
        .gap(px(10.0))
        .child(
            view()
                .p(px(12.0))
                .gap(px(4.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(move || theme().border)
                .child(text("Last 90-Byte Wire HID Packet").font_weight(FontWeight(600)))
                .child(text(move || st().last_report_hex).text_xs().text_color(move || theme().muted_foreground)),
        )
        .child(
            text(move || format!("Virtual Telemetry Stream ({} entries)", store::diag_count()))
                .font_weight(FontWeight(600)),
        )
        .child(
            virtual_list(store::diag_count, diag_row)
                .keys(store::diag_keys)
                .estimated_item_size(px(28.0))
                .flex_1(),
        )
}

fn diag_row(at: Position) -> impl IntoElement {
    let entry = computed(move || store::diag_at(at.index()));
    view()
        .flex_row()
        .justify_between()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(move || theme().border)
        .child(text(move || entry.get().map(|e| format!("#{} {}", e.seq, e.timestamp)).unwrap_or_default()).text_xs())
        .child(text(move || entry.get().map(|e| e.source).unwrap_or_default()).text_xs())
        .child(text(move || entry.get().map(|e| e.outcome).unwrap_or_default()).text_xs())
}
