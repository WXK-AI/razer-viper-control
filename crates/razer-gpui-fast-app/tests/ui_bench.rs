extern crate gpui_kit as gpui;

use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Context, ElementId, Entity, InputEvent as _, MouseMoveEvent, ScrollDelta,
    ScrollEvent, TestAppContext, WindowHandle, px, size,
};
use razer_gpui_fast_app::{ViperFastRoot, ViperStore, state::Section};
use serde::Serialize;
use std::time::Instant;

#[derive(Serialize)]
struct FrameBenchCase {
    name: &'static str,
    frames: usize,
    p50_us: f64,
    p95_us: f64,
    max_us: f64,
}

#[derive(Serialize)]
struct RetainedCheck {
    root_renders_delta: usize,
    sidebar_renders_delta: usize,
    diag_renders_delta: usize,
    hud_renders_delta: usize,
    root_rebuild_frames: Vec<usize>,
    diag_rebuild_frames: Vec<usize>,
}

fn open_center(
    popover: bool,
    w: f32,
    h: f32,
    cx: &mut TestAppContext,
) -> (WindowHandle<Root>, Entity<ViperFastRoot>) {
    cx.update(gpui_kit::init);
    let mut built = None;
    let win = cx.open_window(size(px(w), px(h)), |window, cx| {
        let v = cx.new(|cx| ViperFastRoot::new(popover, window, cx));
        built = Some(v.clone());
        Root::new(v, window, cx)
    });
    (win, built.unwrap())
}

fn click_and_flush(cx: &mut TestAppContext, win: WindowHandle<Root>, id: impl Into<ElementId>) {
    let id = id.into();
    // Separate outermost update_window per click so EventEmitter effects flush and update views cleanly.
    cx.update_window(win.into(), |_, window, cx| {
        window.click(id, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn gpui_fast_interactions_across_all_sections(cx: &mut TestAppContext) {
    assert!(gpui_kit::GPUI_FAST, "must be compiled against gpui-fast backend");
    let (win, root) = open_center(false, 1020., 680., cx);

    cx.update_window(win.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("nav-performance").visible());
    })
    .unwrap();

    click_and_flush(cx, win, "nav-performance");
    click_and_flush(cx, win, "perf-xy-switch");
    click_and_flush(cx, win, ("perf-hz", 500usize));
    click_and_flush(cx, win, "nav-buttons");
    click_and_flush(cx, win, "act-ndpi");
    click_and_flush(cx, win, "nav-wheel");
    click_and_flush(cx, win, "nav-profiles");
    click_and_flush(cx, win, "nav-diagnostics");

    cx.update_window(win.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("diag-container").visible());
    })
    .unwrap();

    click_and_flush(cx, win, "btn-popover");
    cx.update_window(win.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("popover-root").visible());
    })
    .unwrap();

    click_and_flush(cx, win, "full-control-center");
    cx.update_window(win.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("cc-root").visible());
    })
    .unwrap();

    cx.update(|cx| {
        let store = root.read(cx).store.read(cx);
        assert_eq!(store.st.active_profile().polling_rate_hz, 500);
        assert!(store.st.independent_xy);
    });
}

fn summarize(name: &'static str, mut us: Vec<f64>) -> FrameBenchCase {
    let frames = us.len();
    us.sort_by(|a, b| a.total_cmp(b));
    FrameBenchCase {
        name,
        frames,
        p50_us: us[frames / 2],
        p95_us: us[(frames * 95 / 100).min(frames.saturating_sub(1))],
        max_us: *us.last().unwrap_or(&0.0),
    }
}

#[gpui_kit::test]
fn bench_gpui_fast_frames(cx: &mut TestAppContext) {
    assert!(gpui_kit::GPUI_FAST);

    // =========================================================================
    // Suite A: GPUI Fast Retained-Mode Draw Loop (`cx.update` -> `flush_effects` -> `window.draw(cx)`)
    // Measures real production reactive propagation + retained subtree draw without `window.refresh()`.
    // =========================================================================
    let (win, root) = open_center(false, 960., 640., cx);
    let store = cx.update(|cx| root.read(cx).store.clone());
    let mut retained_cases = Vec::new();

    // 1. Cold first frame (retained-mode initialization)
    let mut t0 = Instant::now();
    cx.update_window(win.into(), |_, window, cx| {
        t0 = Instant::now();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    let cold_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    retained_cases.push(FrameBenchCase {
        name: "cold_first_frame_overview",
        frames: 1,
        p50_us: cold_us,
        p95_us: cold_us,
        max_us: cold_us,
    });

    // Helper for reactive frames: updating `store` in outermost `cx.update` flushes StoreEvent ->
    // invalidates subscribed views -> automatically draws via `window.draw(cx).clear(cx)` (app.rs:2455).
    let run_retained_mut_case = |name: &'static str,
                                 frames: usize,
                                 cx: &mut TestAppContext,
                                 store: &Entity<ViperStore>,
                                 mut step: Box<dyn FnMut(usize, &mut ViperStore, &mut Context<ViperStore>)>| {
        let mut us = Vec::with_capacity(frames);
        for i in 0..frames {
            let s = Instant::now();
            cx.update(|cx| {
                store.update(cx, |st, cx| step(i, st, cx));
            });
            us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
        }
        summarize(name, us)
    };

    // 2. Idle unchanged 60 frames (direct retained window.draw without refresh)
    let mut idle_us = Vec::with_capacity(60);
    for _ in 0..60 {
        cx.update_window(win.into(), |_, window, cx| {
            let s = Instant::now();
            window.draw(cx).clear(cx);
            idle_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
        })
        .unwrap();
    }
    retained_cases.push(summarize("idle_unchanged_60_frames", idle_us));

    // 3. DPI stage mutation 60 frames (retains Sidebar, footer, non-active views)
    retained_cases.push(run_retained_mut_case(
        "dpi_stage_mutation_60_frames",
        60,
        cx,
        &store,
        Box::new(|i, s, cx| {
            s.select_stage((i % 3) + 1, cx);
        }),
    ));

    // 4. Full 6-section tab rotation
    retained_cases.push(run_retained_mut_case(
        "full_tab_rotation_60_frames",
        60,
        cx,
        &store,
        Box::new(|i, s, cx| {
            s.set_section(Section::ALL[i % Section::ALL.len()], cx);
        }),
    ));

    // 5. Diagnostics 5,000-row virtual list scroll frames (retained draw)
    cx.update(|cx| {
        store.update(cx, |s, cx| s.set_section(Section::Diagnostics, cx));
    });
    let mut diag_pos = gpui_kit::point(px(480.), px(420.));
    cx.update_window(win.into(), |_, window, cx| {
        window.render_frame(cx);
        diag_pos = window.find("diag-container").bounds().center();
        let mods = window.modifiers();
        window.dispatch_event(
            MouseMoveEvent {
                position: diag_pos,
                pressed_button: None,
                modifiers: mods,
            }
            .to_platform_input(),
            cx,
        );
        window.draw(cx).clear(cx);
    })
    .unwrap();
    let mut scroll_us = Vec::with_capacity(60);
    for i in 0..60usize {
        cx.update_window(win.into(), |_, window, cx| {
            let mods = window.modifiers();
            let s = Instant::now();
            window.dispatch_event(
                ScrollEvent {
                    position: diag_pos,
                    delta: ScrollDelta::Pixels(gpui_kit::point(
                        px(0.),
                        px(if i % 2 == 0 { -32. } else { -16. }),
                    )),
                    modifiers: mods,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.draw(cx).clear(cx);
            scroll_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
        })
        .unwrap();
    }
    retained_cases.push(summarize("diagnostics_5k_list_scroll_60_frames", scroll_us));

    // 6. HUD + DPI tick while 5k Diagnostics table & Sidebar are mounted.
    // Warm all 3 DPI stages so layout widths/heights settle, then measure 60 live ticks
    // and track exact frame indices of any parent/diagnostics rebuilds.
    for w in 1..=3usize {
        cx.update(|cx| {
            store.update(cx, |s, cx| s.hud_dpi_tick(w, format!("Stage {w} active"), cx));
        });
    }
    let (mut prev_root, before_sidebar, mut prev_diag, before_hud) = cx.update(|cx| {
        let r = root.read(cx);
        (
            r.render_count,
            r.sidebar.read(cx).render_count,
            r.diagnostics.read(cx).render_count,
            r.hud.read(cx).render_count,
        )
    });
    let before_root = prev_root;
    let before_diag = prev_diag;
    let mut root_rebuild_frames = Vec::new();
    let mut diag_rebuild_frames = Vec::new();
    let mut case6_us = Vec::with_capacity(60);

    for i in 0..60usize {
        let s = Instant::now();
        cx.update(|cx| {
            store.update(cx, |st, cx| {
                st.hud_dpi_tick((i % 3) + 1, format!("Stage {} active", (i % 3) + 1), cx);
            });
        });
        case6_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);

        let (cur_root, cur_diag) = cx.update(|cx| {
            let r = root.read(cx);
            (r.render_count, r.diagnostics.read(cx).render_count)
        });
        if cur_root > prev_root {
            root_rebuild_frames.push(i);
            prev_root = cur_root;
        }
        if cur_diag > prev_diag {
            diag_rebuild_frames.push(i);
            prev_diag = cur_diag;
        }
    }
    retained_cases.push(summarize("hud_dpi_tick_with_5k_diagnostics_mounted", case6_us));

    let (after_root, after_sidebar, after_diag, after_hud) = cx.update(|cx| {
        let r = root.read(cx);
        (
            r.render_count,
            r.sidebar.read(cx).render_count,
            r.diagnostics.read(cx).render_count,
            r.hud.read(cx).render_count,
        )
    });
    let retained = RetainedCheck {
        root_renders_delta: after_root - before_root,
        sidebar_renders_delta: after_sidebar - before_sidebar,
        diag_renders_delta: after_diag - before_diag,
        hud_renders_delta: after_hud - before_hud,
        root_rebuild_frames,
        diag_rebuild_frames,
    };
    println!("GPUI_FAST_RETAINED_CHECK:{}", serde_json::to_string(&retained).unwrap());
    assert!(
        retained.root_renders_delta <= 1,
        "expected >=98% ViperFastRoot retention, got {}",
        retained.root_renders_delta
    );
    assert_eq!(retained.sidebar_renders_delta, 0, "SidebarView must stay 100% retained");
    assert!(
        retained.diag_renders_delta <= 1,
        "expected >=98% DiagnosticsPanelView retention, got {}",
        retained.diag_renders_delta
    );
    assert_eq!(retained.hud_renders_delta, 60, "HudBannerView must re-render on each HUD/DPI tick");

    // 7. Compact popover 60 frames (retained draw)
    let (pop_win, pop_root) = open_center(true, 360., 520., cx);
    let pop_store = cx.update(|cx| pop_root.read(cx).store.clone());
    cx.update_window(pop_win.into(), |_, window, cx| {
        window.draw(cx).clear(cx);
    })
    .unwrap();
    let mut pop_us = Vec::with_capacity(60);
    for i in 0..60usize {
        if i % 10 == 0 {
            let s = Instant::now();
            cx.update(|cx| {
                pop_store.update(cx, |st, cx| st.select_stage((i % 3) + 1, cx));
            });
            pop_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
        } else {
            cx.update_window(pop_win.into(), |_, window, cx| {
                let s = Instant::now();
                window.draw(cx).clear(cx);
                pop_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
            })
            .unwrap();
        }
    }
    retained_cases.push(summarize("popover_compact_60_frames", pop_us));

    // =========================================================================
    // Suite B: Forced-Refresh Parity (`window.render_frame(cx)` = refresh+draw)
    // Direct apples-to-apples comparison against `arch/rust-gpui` harness.
    // =========================================================================
    let (f_win, f_root) = open_center(false, 960., 640., cx);
    let f_store = cx.update(|cx| f_root.read(cx).store.clone());
    cx.update_window(f_win.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();

    let run_forced_case = |name: &'static str,
                           frames: usize,
                           cx: &mut TestAppContext,
                           store: &Entity<ViperStore>,
                           win: WindowHandle<Root>,
                           mut step: Box<dyn FnMut(usize, &mut ViperStore, &mut Context<ViperStore>)>| {
        let mut us = Vec::with_capacity(frames);
        for i in 0..frames {
            cx.update(|cx| {
                store.update(cx, |s, cx| step(i, s, cx));
            });
            cx.update_window(win.into(), |_, window, cx| {
                let s = Instant::now();
                window.render_frame(cx);
                us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
            })
            .unwrap();
        }
        summarize(name, us)
    };

    let mut forced_cases = Vec::new();
    forced_cases.push(run_forced_case(
        "idle_unchanged_60_frames",
        60,
        cx,
        &f_store,
        f_win,
        Box::new(|_, _, _| {}),
    ));
    forced_cases.push(run_forced_case(
        "dpi_stage_mutation_60_frames",
        60,
        cx,
        &f_store,
        f_win,
        Box::new(|i, s, cx| {
            s.select_stage((i % 3) + 1, cx);
        }),
    ));
    forced_cases.push(run_forced_case(
        "full_tab_rotation_60_frames",
        60,
        cx,
        &f_store,
        f_win,
        Box::new(|i, s, cx| {
            s.set_section(Section::ALL[i % Section::ALL.len()], cx);
        }),
    ));
    cx.update(|cx| {
        f_store.update(cx, |s, cx| s.set_section(Section::Diagnostics, cx));
    });
    cx.update_window(f_win.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
    let mut f_scroll_us = Vec::with_capacity(60);
    for i in 0..60usize {
        cx.update_window(f_win.into(), |_, window, cx| {
            let s = Instant::now();
            window.scroll(
                "diag-container",
                ScrollDelta::Pixels(gpui_kit::point(
                    px(0.),
                    px(if i % 2 == 0 { -32. } else { -16. }),
                )),
                cx,
            );
            window.render_frame(cx);
            f_scroll_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
        })
        .unwrap();
    }
    forced_cases.push(summarize("diagnostics_5k_list_scroll_60_frames", f_scroll_us));
    forced_cases.push(run_forced_case(
        "hud_dpi_tick_with_5k_diagnostics_mounted",
        60,
        cx,
        &f_store,
        f_win,
        Box::new(|i, s, cx| {
            s.hud_dpi_tick((i % 3) + 1, format!("Stage {} active", (i % 3) + 1), cx);
        }),
    ));

    println!("GPUI_FAST_BENCH_JSON:{}", serde_json::to_string(&retained_cases).unwrap());
    println!("GPUI_FAST_FORCED_REFRESH_JSON:{}", serde_json::to_string(&forced_cases).unwrap());
}
