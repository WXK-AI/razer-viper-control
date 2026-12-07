pub mod state;

use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px, rgb, size,
};
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, VirtualListScrollHandle,
    button::{Button, ButtonVariants as _},
    h_flex,
    progress::Progress,
    slider::{Slider, SliderEvent, SliderState},
    switch::Switch,
    tag::Tag,
    v_flex, v_virtual_list,
};
use razer_core::{
    ButtonAction, MouseButtonTarget, PhysicalControl, ProfilePreset, ScrollDirection,
    ScrollWheelMode,
};
use state::{Section, ViperState};
use std::rc::Rc;

const RAZER_GREEN: u32 = 0x44D62C;

pub struct ViperControlCenter {
    pub st: ViperState,
    dpi_slider: Entity<SliderState>,
    y_dpi_slider: Entity<SliderState>,
    wheel_slider: Entity<SliderState>,
    scroll_handle: VirtualListScrollHandle,
    _subs: Vec<Subscription>,
}

impl ViperControlCenter {
    pub fn new(popover_mode: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let st = ViperState::new(popover_mode);
        let x_val = st.active_profile().active_dpi() as f32;
        let y_val = st.active_profile().active_dpi_y() as f32;
        let wheel_val = st.active_profile().wheel_settings.software.vertical_speed_multiplier as f32;

        let dpi_slider = cx.new(|_| SliderState::new().min(100.).max(30_000.).step(50.).default_value(x_val));
        let y_dpi_slider = cx.new(|_| SliderState::new().min(100.).max(30_000.).step(50.).default_value(y_val));
        let wheel_slider = cx.new(|_| SliderState::new().min(0.25).max(3.0).step(0.05).default_value(wheel_val));

        let subs = vec![
            cx.subscribe(&dpi_slider, |this, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = ev {
                    let cur_y = this.st.active_profile().active_dpi_y();
                    this.st.set_xy_dpi(val.start() as u16, cur_y);
                    cx.notify();
                }
            }),
            cx.subscribe(&y_dpi_slider, |this, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = ev {
                    let cur_x = this.st.active_profile().active_dpi();
                    this.st.set_xy_dpi(cur_x, val.start() as u16);
                    cx.notify();
                }
            }),
            cx.subscribe(&wheel_slider, |this, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = ev {
                    this.st.active_profile_mut().wheel_settings.software.vertical_speed_multiplier =
                        razer_core::SoftwareWheelSettings::sanitized_speed_multiplier(val.start() as f64);
                    cx.notify();
                }
            }),
        ];
        let _ = window;

        Self {
            st,
            dpi_slider,
            y_dpi_slider,
            wheel_slider,
            scroll_handle: VirtualListScrollHandle::new(),
            _subs: subs,
        }
    }

    fn sync_sliders(&self, window: &mut Window, cx: &mut Context<Self>) {
        let x = self.st.active_profile().active_dpi() as f32;
        let y = self.st.active_profile().active_dpi_y() as f32;
        self.dpi_slider.update(cx, |s, cx| s.set_value(x, window, cx));
        self.y_dpi_slider.update(cx, |s, cx| s.set_value(y, window, cx));
    }

    fn render_popover(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let bat = self.st.device_state.battery_percent.unwrap_or(0);
        let active_stage = self.st.active_profile().active_stage;
        let active_dpi = self.st.active_profile().active_dpi();
        let stages = self.st.active_profile().dpi_stages.clone();
        let polling = self.st.active_profile().polling_rate_hz;
        let profiles: Vec<(uuid::Uuid, String, bool)> = self
            .st
            .bundle
            .profiles
            .iter()
            .map(|p| (p.id, p.name.clone(), p.id == self.st.active_profile().id))
            .collect();

        v_flex()
            .id("popover-root")
            .test_support()
            .size_full()
            .p_4()
            .gap_3()
            .bg(t.background)
            .text_color(t.foreground)
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(h_flex().gap_2().items_center().child(Tag::secondary().child("1532:00B8")).child(div().font_bold().child("Viper V3 HS")))
                    .child(div().font_bold().text_color(rgb(RAZER_GREEN)).child(format!("{bat}%"))),
            )
            .child(Progress::new("pop-bat").value(bat as f32).w_full())
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().text_sm().text_color(t.muted_foreground).child(format!("DPI Stages ({active_dpi} DPI)")))
                    .child(h_flex().gap_2().children(stages.into_iter().enumerate().map(|(i, dpi)| {
                        let s = i + 1;
                        let btn = Button::new(("pop-stage", s)).xsmall().label(format!("{dpi}"));
                        let btn = if s == active_stage { btn.primary() } else { btn.outline() };
                        btn.on_click(cx.listener(move |this, _, w, cx| {
                            this.st.select_stage(s);
                            this.sync_sliders(w, cx);
                            cx.notify();
                        }))
                    }))),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().text_sm().text_color(t.muted_foreground).child("Polling Rate"))
                    .child(h_flex().gap_2().children([125u16, 500, 1000].into_iter().map(|hz| {
                        let btn = Button::new(("pop-hz", hz as usize)).xsmall().label(format!("{hz} Hz"));
                        let btn = if polling == hz { btn.primary() } else { btn.outline() };
                        btn.on_click(cx.listener(move |this, _, _, cx| {
                            this.st.set_polling_rate(hz);
                            cx.notify();
                        }))
                    }))),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().text_sm().text_color(t.muted_foreground).child("Profiles"))
                    .child(h_flex().gap_2().children(profiles.into_iter().enumerate().map(|(i, (pid, name, act))| {
                        let btn = Button::new(("pop-prof", i)).xsmall().label(name);
                        let btn = if act { btn.primary() } else { btn.outline() };
                        btn.on_click(cx.listener(move |this, _, w, cx| {
                            this.st.select_profile(pid);
                            this.sync_sliders(w, cx);
                            cx.notify();
                        }))
                    }))),
            )
            .child(
                h_flex()
                    .mt_auto()
                    .justify_between()
                    .child(
                        Button::new("full-control-center")
                            .xsmall()
                            .outline()
                            .label("Full Control Center")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.st.popover_mode = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("pop-apply")
                            .xsmall()
                            .primary()
                            .label("Apply")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.st.apply_to_hardware();
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_overview(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let bat = self.st.device_state.battery_percent.unwrap_or(0);
        let drain = self
            .st
            .battery_history
            .estimated_drain_per_hour()
            .map(|d| format!("{d:.1}% / hr"))
            .unwrap_or_else(|| "Sampling…".into());
        let p = self.st.active_profile();
        let stages = p.dpi_stages.clone();
        let active_stage = p.active_stage;
        let samples: Vec<u8> = self.st.battery_history.samples().iter().map(|s| s.percent).collect();

        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        v_flex()
                            .flex_1()
                            .p_3()
                            .gap_1()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(t.border)
                            .bg(t.secondary)
                            .child(div().text_sm().text_color(t.muted_foreground).child("Battery Health"))
                            .child(div().text_xl().font_bold().child(format!("{bat}%")))
                            .child(Progress::new("ov-bat").value(bat as f32).w_full())
                            .child(div().text_xs().text_color(t.muted_foreground).child(format!("Drain: {drain}"))),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .p_3()
                            .gap_1()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(t.border)
                            .bg(t.secondary)
                            .child(div().text_sm().text_color(t.muted_foreground).child("Active Sensitivity"))
                            .child(div().text_xl().font_bold().child(format!("{}x{} DPI", p.active_dpi(), p.active_dpi_y())))
                            .child(div().text_xs().text_color(t.muted_foreground).child(format!("Stage {active_stage} • {} Hz", p.polling_rate_hz))),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .p_3()
                            .gap_1()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(t.border)
                            .bg(t.secondary)
                            .child(div().text_sm().text_color(t.muted_foreground).child("Hardware Sync"))
                            .child(div().text_lg().font_bold().child(self.st.apply_status.clone()))
                            .child(div().text_xs().text_color(t.muted_foreground).child("Verified readback active")),
                    ),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(
                        h_flex()
                            .justify_between()
                            .child(div().font_semibold().child("24h Battery Telemetry"))
                            .child(div().text_xs().text_color(t.muted_foreground).child("Adaptive Poll: 5s visible / 30s idle")),
                    )
                    .child(
                        h_flex()
                            .h(px(64.))
                            .items_end()
                            .gap_1()
                            .p_2()
                            .rounded(px(6.))
                            .bg(t.background)
                            .children(samples.into_iter().map(|pct| {
                                let bar_h = ((pct as f32 / 100.0) * 44.0).max(4.0);
                                div()
                                    .flex_1()
                                    .h(px(bar_h))
                                    .rounded(px(3.))
                                    .bg(rgb(RAZER_GREEN))
                            })),
                    ),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child("Quick Actions"))
                    .child(
                        Switch::new("ov-auto-switch")
                            .checked(self.st.auto_switch_enabled)
                            .label("Auto-switch profile per foreground app")
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.st.auto_switch_enabled = *on;
                                cx.notify();
                            })),
                    )
                    .child(h_flex().gap_2().children(stages.into_iter().enumerate().map(|(i, dpi)| {
                        let s = i + 1;
                        let b = Button::new(("ov-stage", s)).small().label(format!("S{s}: {dpi}"));
                        let b = if s == active_stage { b.primary() } else { b.outline() };
                        b.on_click(cx.listener(move |this, _, w, cx| {
                            this.st.select_stage(s);
                            this.sync_sliders(w, cx);
                            cx.notify();
                        }))
                    }))),
            )
    }

    fn render_performance(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let p = self.st.active_profile();
        let xs = p.dpi_stages.clone();
        let ys = p.resolved_dpi_stages_y();
        let active_stage = p.active_stage;
        let polling = p.polling_rate_hz;
        let max_dpi = xs.iter().chain(ys.iter()).copied().max().unwrap_or(3200).max(1600) as f32;

        v_flex()
            .gap_3()
            .child(
                v_flex()
                    .p_3()
                    .gap_3()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(
                        h_flex()
                            .justify_between()
                            .child(div().font_semibold().child("DPI Stages Curve"))
                            .child(
                                Switch::new("perf-xy-switch")
                                    .checked(self.st.independent_xy)
                                    .label("Independent X / Y Axis DPI")
                                    .on_click(cx.listener(|this, on: &bool, w, cx| {
                                        this.st.toggle_independent_xy(*on);
                                        this.sync_sliders(w, cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .h(px(100.))
                            .items_end()
                            .gap_3()
                            .p_3()
                            .rounded(px(8.))
                            .bg(t.background)
                            .children((0..xs.len()).map(|i| {
                                let hx = ((xs[i] as f32 / max_dpi) * 68.0).max(6.0);
                                let hy = ((ys[i] as f32 / max_dpi) * 68.0).max(6.0);
                                let col_x = if i + 1 == active_stage { rgb(RAZER_GREEN) } else { rgb(0x526071) };
                                v_flex()
                                    .flex_1()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .items_end()
                                            .gap_1()
                                            .child(div().w(px(18.)).h(px(hx)).rounded(px(3.)).bg(col_x))
                                            .when(self.st.independent_xy, |el| {
                                                el.child(div().w(px(18.)).h(px(hy)).rounded(px(3.)).bg(rgb(0x3B82F6)))
                                            }),
                                    )
                                    .child(div().text_xs().child(format!("S{}:{}", i + 1, xs[i])))
                            })),
                    )
                    .child(h_flex().gap_2().children((1..=xs.len()).map(|s| {
                        let b = Button::new(("perf-stage", s)).small().label(format!("Stage {s}"));
                        let b = if s == active_stage { b.primary() } else { b.outline() };
                        b.on_click(cx.listener(move |this, _, w, cx| {
                            this.st.select_stage(s);
                            this.sync_sliders(w, cx);
                            cx.notify();
                        }))
                    })))
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(div().w(px(110.)).text_sm().child(format!("X DPI: {}", p.active_dpi())))
                            .child(div().flex_1().child(Slider::new(&self.dpi_slider).horizontal())),
                    )
                    .when(self.st.independent_xy, |el| {
                        el.child(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .child(div().w(px(110.)).text_sm().child(format!("Y DPI: {}", p.active_dpi_y())))
                                .child(div().flex_1().child(Slider::new(&self.y_dpi_slider).horizontal())),
                        )
                    }),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child("USB / Wireless Polling Rate"))
                    .child(h_flex().gap_2().children([125u16, 500, 1000].into_iter().map(|hz| {
                        let b = Button::new(("perf-hz", hz as usize)).label(format!("{hz} Hz"));
                        let b = if polling == hz { b.primary() } else { b.outline() };
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.st.set_polling_rate(hz);
                            cx.notify();
                        }))
                    }))),
            )
    }

    fn render_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let border_col = cx.theme().border;
        let sec_col = cx.theme().secondary;
        let muted_fg = cx.theme().muted_foreground;
        let sel = self.st.selected_button;
        let warnings = self.st.button_warnings();
        let cur_action = self
            .st
            .active_profile()
            .button_mappings
            .get(&sel)
            .cloned()
            .unwrap_or(ButtonAction::Passthrough);

        let zone_btn = |ctrl: PhysicalControl, label: &'static str, cx: &mut Context<Self>| {
            let active = sel == ctrl;
            let b = Button::new(("zone", ctrl as usize)).xsmall().label(label);
            let b = if active { b.primary() } else { b.outline() };
            b.on_click(cx.listener(move |this, _, _, cx| {
                this.st.selected_button = ctrl;
                cx.notify();
            }))
        };

        v_flex()
            .gap_3()
            .when(warnings > 0, |el| {
                el.child(
                    div()
                        .p_3()
                        .rounded(px(8.))
                        .bg(rgb(0x7F1D1D))
                        .text_sm()
                        .child("Safety Warning: keep at least one Left and one Right click action, or use Ctrl+Opt+Cmd+R."),
                )
            })
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(
                        // Interactive Viper V3 Schematic Shell built with GPUI flex/border geometry
                        v_flex()
                            .w(px(220.))
                            .p_3()
                            .gap_2()
                            .items_center()
                            .rounded(px(28.))
                            .border_2()
                            .border_color(border_col)
                            .bg(sec_col)
                            .child(div().text_xs().text_color(muted_fg).child("VIPER V3 SCHEMATIC"))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(zone_btn(PhysicalControl::LeftClick, "LMB", cx))
                                    .child(zone_btn(PhysicalControl::WheelClick, "WHL", cx))
                                    .child(zone_btn(PhysicalControl::RightClick, "RMB", cx)),
                            )
                            .child(zone_btn(PhysicalControl::DpiButton, "DPI", cx))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(zone_btn(PhysicalControl::SideButton2, "S2 Fwd", cx))
                                    .child(zone_btn(PhysicalControl::SideButton1, "S1 Back", cx)),
                            )
                            .child(div().size(px(16.)).rounded(px(8.)).border_2().border_color(rgb(RAZER_GREEN))),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .p_3()
                            .gap_2()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(border_col)
                            .bg(sec_col)
                            .child(div().font_semibold().child(format!("Control: {}", sel.display_name())))
                            .child(div().text_sm().text_color(muted_fg).child(format!("Action: {}", cur_action.display_name())))
                            .child(h_flex().gap_2().flex_wrap().children([
                                Button::new("act-pass").xsmall().outline().label("Passthrough").on_click(cx.listener(|this, _, _, cx| {
                                    let c = this.st.selected_button;
                                    this.st.set_button_action(c, ButtonAction::Passthrough);
                                    cx.notify();
                                })),
                                Button::new("act-dis").xsmall().outline().label("Disabled").on_click(cx.listener(|this, _, _, cx| {
                                    let c = this.st.selected_button;
                                    this.st.set_button_action(c, ButtonAction::Disabled);
                                    cx.notify();
                                })),
                                Button::new("act-ndpi").xsmall().outline().label("Next DPI").on_click(cx.listener(|this, _, _, cx| {
                                    let c = this.st.selected_button;
                                    this.st.set_button_action(c, ButtonAction::NextDpiStage);
                                    cx.notify();
                                })),
                                Button::new("act-lmb").xsmall().outline().label("Left Click").on_click(cx.listener(|this, _, _, cx| {
                                    let c = this.st.selected_button;
                                    this.st.set_button_action(c, ButtonAction::MouseButton(MouseButtonTarget::Left));
                                    cx.notify();
                                })),
                            ]))
                            .child(div().text_xs().text_color(muted_fg).child("macOS Shortcut Presets"))
                            .child(h_flex().gap_2().flex_wrap().children(ViperState::shortcuts().iter().enumerate().take(6).map(|(i, pr)| {
                                let sc = pr.shortcut;
                                Button::new(("sc-preset", i)).xsmall().outline().label(format!("{} ({})", pr.title, sc.display_name())).on_click(cx.listener(move |this, _, _, cx| {
                                    let c = this.st.selected_button;
                                    this.st.set_button_action(c, ButtonAction::KeyboardShortcut(sc));
                                    cx.notify();
                                }))
                            }))),
                    ),
            )
    }

    fn render_wheel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let hw_mode = self.st.active_profile().wheel_settings.hardware.scroll_mode.unwrap_or(ScrollWheelMode::Tactile);
        let dir = self.st.active_profile().wheel_settings.software.scroll_direction;
        let speed = self.st.active_profile().wheel_settings.software.vertical_speed_multiplier;

        v_flex()
            .gap_3()
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child("Hardware Scroll Wheel"))
                    .child(h_flex().gap_2().children([
                        (ScrollWheelMode::Tactile, "Tactile", 0usize),
                        (ScrollWheelMode::FreeSpin, "Free Spin", 1usize),
                    ].into_iter().map(|(m, label, idx)| {
                        let b = Button::new(("wh-mode", idx)).small().label(label);
                        let b = if hw_mode == m { b.primary() } else { b.outline() };
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.st.set_scroll_mode(m);
                            cx.notify();
                        }))
                    }))),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child(format!("Software Wheel ({speed:.2}x)")))
                    .child(h_flex().gap_2().children([
                        (ScrollDirection::Normal, "Normal", 0usize),
                        (ScrollDirection::Inverted, "Inverted (Natural)", 1usize),
                    ].into_iter().map(|(d, label, idx)| {
                        let b = Button::new(("wh-dir", idx)).small().label(label);
                        let b = if dir == d { b.primary() } else { b.outline() };
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.st.set_scroll_dir(d);
                            cx.notify();
                        }))
                    })))
                    .child(Slider::new(&self.wheel_slider).horizontal()),
            )
    }

    fn render_profiles(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let active_id = self.st.active_profile().id;
        let profiles = self.st.bundle.profiles.clone();

        v_flex()
            .gap_3()
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child("Profiles & Per-App Auto-Switch"))
                    .children(profiles.into_iter().enumerate().map(|(i, pr)| {
                        let is_act = pr.id == active_id;
                        let pid = pr.id;
                        let btn = Button::new(("prof-act", i)).xsmall().label(if is_act { "Active" } else { "Activate" });
                        let btn = if is_act { btn.primary() } else { btn.outline() };
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(div().text_sm().child(format!("{} — {} DPI @ {} Hz", pr.name, pr.active_dpi(), pr.polling_rate_hz)))
                            .child(btn.on_click(cx.listener(move |this, _, w, cx| {
                                this.st.select_profile(pid);
                                this.sync_sliders(w, cx);
                                cx.notify();
                            })))
                    })),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child("Add Preset & JSON Portability"))
                    .child(h_flex().gap_2().flex_wrap().children(ProfilePreset::all().into_iter().enumerate().map(|(i, pr)| {
                        Button::new(("add-pr", i)).xsmall().outline().label(pr.name).on_click(cx.listener(move |this, _, w, cx| {
                            this.st.add_preset(&pr);
                            this.sync_sliders(w, cx);
                            cx.notify();
                        }))
                    })))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Button::new("export-json").xsmall().outline().label("Export JSON").on_click(cx.listener(|this, _, _, cx| {
                                this.st.export_json();
                                cx.notify();
                            })))
                            .child(Button::new("import-json").xsmall().outline().label("Merge Import").on_click(cx.listener(|this, _, _, cx| {
                                this.st.import_merge();
                                cx.notify();
                            }))),
                    ),
            )
    }

    fn render_diagnostics(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let count = self.st.capture_log.len();
        let item_sizes = Rc::new(vec![size(px(720.), px(26.)); count]);
        let log = self.st.capture_log.clone();

        v_flex()
            .flex_1()
            .gap_3()
            .child(
                v_flex()
                    .p_3()
                    .gap_1()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.secondary)
                    .child(div().font_semibold().child("Last 90-Byte Wire HID Packet & XOR CRC"))
                    .child(div().text_xs().text_color(t.muted_foreground).child(self.st.last_report_hex.clone())),
            )
            .child(div().font_semibold().child(format!("Live Input Tap Stream ({count} events — v_virtual_list)")))
            .child(
                div()
                    .id("diag-container")
                    .test_support()
                    .flex_1()
                    .min_h(px(260.))
                    .border_1()
                    .border_color(t.border)
                    .rounded(px(8.))
                    .bg(t.secondary)
                    .child(
                        v_virtual_list(cx.entity(), "diag-vlist", item_sizes, move |_, range, _, cx| {
                            let border = cx.theme().border;
                            range
                                .map(|idx| {
                                    let row = &log[idx];
                                    h_flex()
                                        .h(px(26.))
                                        .px_3()
                                        .justify_between()
                                        .items_center()
                                        .border_b_1()
                                        .border_color(border)
                                        .text_xs()
                                        .child(format!("#{} {}", row.seq, row.timestamp))
                                        .child(row.source)
                                        .child(row.outcome)
                                })
                                .collect()
                        })
                        .track_scroll(&self.scroll_handle),
                    ),
            )
    }
}

impl Render for ViperControlCenter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.st.frame_counter += 1;
        if self.st.popover_mode {
            return self.render_popover(cx).into_any_element();
        }
        let t = cx.theme();
        let p = self.st.active_profile();
        let bat = self.st.device_state.battery_percent.unwrap_or(0);
        let subtitle = SharedString::from(format!(
            "{} • Profile: {} • {}x{} DPI @ {} Hz",
            self.st.backend.backend_name(),
            p.name,
            p.active_dpi(),
            p.active_dpi_y(),
            p.polling_rate_hz
        ));
        let hud = self.st.hud_banner.clone();

        h_flex()
            .id("cc-root")
            .test_support()
            .size_full()
            .bg(t.background)
            .text_color(t.foreground)
            .child(
                v_flex()
                    .w(px(210.))
                    .h_full()
                    .p_3()
                    .gap_2()
                    .bg(t.secondary)
                    .border_r_1()
                    .border_color(t.border)
                    .child(div().text_sm().font_bold().text_color(rgb(RAZER_GREEN)).child("VIPER V3 • GPUI"))
                    .children(Section::ALL.into_iter().map(|sec| {
                        let is_cur = self.st.section == sec;
                        let btn = Button::new(sec.nav_id()).small().label(sec.title());
                        let btn = if is_cur { btn.primary() } else { btn.ghost() };
                        btn.on_click(cx.listener(move |this, _, _, cx| {
                            this.st.section = sec;
                            cx.notify();
                        }))
                    }))
                    .child(
                        div()
                            .mt_auto()
                            .text_xs()
                            .text_color(t.muted_foreground)
                            .child(format!("Tray: {}", self.st.menu_bar_preview())),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p_4()
                    .gap_3()
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .id("section-title")
                                            .role(Role::Heading)
                                            .text_xl()
                                            .font_bold()
                                            .child(self.st.section.title()),
                                    )
                                    .child(div().text_xs().text_color(t.muted_foreground).child(subtitle)),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .gap_2()
                                    .child(Tag::secondary().child(format!("Bat {bat}%")))
                                    .child(
                                        Button::new("btn-popover")
                                            .xsmall()
                                            .outline()
                                            .label("Compact Popover")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.st.popover_mode = true;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-apply")
                                            .xsmall()
                                            .primary()
                                            .label("Apply Hardware")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.st.apply_to_hardware();
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .when_some(hud, |el, msg| {
                        el.child(
                            h_flex()
                                .id("hud-banner")
                                .px_3()
                                .py_2()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgb(RAZER_GREEN))
                                .bg(t.secondary)
                                .justify_between()
                                .child(div().text_sm().font_semibold().text_color(rgb(RAZER_GREEN)).child(msg))
                                .child(
                                    Button::new("hud-dismiss")
                                        .xsmall()
                                        .ghost()
                                        .label("Dismiss")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.st.hud_banner = None;
                                            cx.notify();
                                        })),
                                ),
                        )
                    })
                    .child(match self.st.section {
                        Section::Overview => self.render_overview(cx).into_any_element(),
                        Section::Performance => self.render_performance(cx).into_any_element(),
                        Section::Buttons => self.render_buttons(cx).into_any_element(),
                        Section::Wheel => self.render_wheel(cx).into_any_element(),
                        Section::Profiles => self.render_profiles(cx).into_any_element(),
                        Section::Diagnostics => self.render_diagnostics(cx).into_any_element(),
                    }),
            )
            .into_any_element()
    }
}
