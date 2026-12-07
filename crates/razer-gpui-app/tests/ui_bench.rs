use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, ScrollDelta, TestAppContext, px, size};
use razer_gpui_app::{ViperControlCenter, state::Section};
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

fn open_center(
    popover: bool,
    w: f32,
    h: f32,
    cx: &mut TestAppContext,
) -> (gpui_kit::WindowHandle<Root>, Entity<ViperControlCenter>) {
    cx.update(gpui_kit::init);
    let mut built = None;
    let win = cx.open_window(size(px(w), px(h)), |window, cx| {
        let v = cx.new(|cx| ViperControlCenter::new(popover, window, cx));
        built = Some(v.clone());
        Root::new(v, window, cx)
    });
    (win, built.unwrap())
}

#[gpui_kit::test]
fn gpui_upstream_interactions_across_all_sections(cx: &mut TestAppContext) {
    let (win, view) = open_center(false, 1020., 680., cx);

    cx.update_window(win.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("nav-performance").visible());

        window.click("nav-performance", cx);
        window.click("perf-xy-switch", cx);
        window.click(("perf-hz", 500usize), cx);
        window.click("nav-buttons", cx);
        window.click("act-ndpi", cx);
        window.click("nav-wheel", cx);
        window.click("nav-profiles", cx);
        window.click("nav-diagnostics", cx);
        assert!(window.find("diag-container").visible());

        window.click("btn-popover", cx);
        assert!(window.find("popover-root").visible());
        window.click("full-control-center", cx);
        assert!(window.find("cc-root").visible());
    })
    .unwrap();

    cx.update(|cx| {
        assert_eq!(view.read(cx).st.active_profile().polling_rate_hz, 500);
        assert!(view.read(cx).st.independent_xy);
    });
}

#[gpui_kit::test]
fn bench_gpui_upstream_frames(cx: &mut TestAppContext) {
    let (win, view) = open_center(false, 960., 640., cx);
    let mut cases = Vec::new();

    // 1. Cold first frame
    let mut t0 = Instant::now();
    cx.update_window(win.into(), |_, window, cx| {
        t0 = Instant::now();
        window.render_frame(cx);
    })
    .unwrap();
    let cold_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    cases.push(FrameBenchCase {
        name: "cold_first_frame_overview",
        frames: 1,
        p50_us: cold_us,
        p95_us: cold_us,
        max_us: cold_us,
    });

    let run_case = |name: &'static str,
                    frames: usize,
                    cx: &mut TestAppContext,
                    view: &Entity<ViperControlCenter>,
                    win: gpui_kit::WindowHandle<Root>,
                    mut step: Box<dyn FnMut(usize, &mut ViperControlCenter, &mut gpui_kit::Context<ViperControlCenter>)>| {
        let mut us = Vec::with_capacity(frames);
        for i in 0..frames {
            cx.update_window(win.into(), |_, window, cx| {
                view.update(cx, |v, cx| step(i, v, cx));
                let s = Instant::now();
                window.render_frame(cx);
                us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
            })
            .unwrap();
        }
        us.sort_by(|a, b| a.total_cmp(b));
        FrameBenchCase {
            name,
            frames,
            p50_us: us[us.len() / 2],
            p95_us: us[(us.len() * 95 / 100).min(us.len() - 1)],
            max_us: *us.last().unwrap_or(&0.0),
        }
    };

    // 2. Idle unchanged frames
    cases.push(run_case(
        "idle_unchanged_60_frames",
        60,
        cx,
        &view,
        win,
        Box::new(|_, _, _| {}),
    ));

    // 3. DPI stage mutation per frame (with cx.notify)
    cases.push(run_case(
        "dpi_stage_mutation_60_frames",
        60,
        cx,
        &view,
        win,
        Box::new(|i, v, cx| {
            v.st.select_stage((i % 3) + 1);
            cx.notify();
        }),
    ));

    // 4. Full 6-section tab rotation
    cases.push(run_case(
        "full_tab_rotation_60_frames",
        60,
        cx,
        &view,
        win,
        Box::new(|i, v, cx| {
            v.st.section = Section::ALL[i % Section::ALL.len()];
            cx.notify();
        }),
    ));

    // 5. Diagnostics 5,000-row virtual list scroll frames
    cx.update_window(win.into(), |_, window, cx| {
        view.update(cx, |v, cx| {
            v.st.section = Section::Diagnostics;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();
    let mut scroll_us = Vec::with_capacity(60);
    for i in 0..60usize {
        cx.update_window(win.into(), |_, window, cx| {
            let s = Instant::now();
            window.scroll(
                "diag-container",
                ScrollDelta::Pixels(gpui_kit::point(px(0.), px(if i % 2 == 0 { -32. } else { -16. }))),
                cx,
            );
            window.render_frame(cx);
            scroll_us.push(s.elapsed().as_secs_f64() * 1_000_000.0);
        })
        .unwrap();
    }
    scroll_us.sort_by(|a, b| a.total_cmp(b));
    cases.push(FrameBenchCase {
        name: "diagnostics_5k_list_scroll_60_frames",
        frames: 60,
        p50_us: scroll_us[scroll_us.len() / 2],
        p95_us: scroll_us[(scroll_us.len() * 95 / 100).min(scroll_us.len() - 1)],
        max_us: *scroll_us.last().unwrap_or(&0.0),
    });

    // 6. HUD + DPI tick while 5k Diagnostics table & Sidebar are mounted
    cases.push(run_case(
        "hud_dpi_tick_with_5k_diagnostics_mounted",
        60,
        cx,
        &view,
        win,
        Box::new(|i, v, cx| {
            v.st.hud_banner = Some(format!("Stage {} active", (i % 3) + 1));
            v.st.active_profile_mut().active_stage = (i % 3) + 1;
            cx.notify();
        }),
    ));

    // 7. Compact popover 60 frames
    let (pop_win, pop_view) = open_center(true, 360., 520., cx);
    cases.push(run_case(
        "popover_compact_60_frames",
        60,
        cx,
        &pop_view,
        pop_win,
        Box::new(|i, v, cx| {
            if i % 10 == 0 {
                v.st.select_stage((i % 3) + 1);
                cx.notify();
            }
        }),
    ));

    println!("GPUI_BENCH_JSON:{}", serde_json::to_string(&cases).unwrap());
}
