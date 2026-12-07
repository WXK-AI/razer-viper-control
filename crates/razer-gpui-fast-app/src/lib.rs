extern crate gpui_kit as gpui;

pub mod state;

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
use gpui_kit::{
    AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, SharedString, Size, StatefulInteractiveElement as _,
    Styled as _, Subscription, TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
    rgb, size,
};
use razer_core::{
    ButtonAction, MouseButtonTarget, PhysicalControl, ProfilePreset, ScrollDirection,
    ScrollWheelMode, SoftwareWheelSettings,
};
use state::{Section, ViperState};
use std::rc::Rc;
use uuid::Uuid;

const RAZER_GREEN: u32 = 0x44D62C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreEvent {
    NavigationChanged,
    DpiOrHudChanged,
    ButtonsChanged,
    WheelChanged,
    ProfilesChanged,
    PopoverToggled,
}

pub struct ViperStore {
    pub st: ViperState,
}

impl EventEmitter<StoreEvent> for ViperStore {}

impl ViperStore {
    pub fn new(popover_mode: bool) -> Self {
        Self {
            st: ViperState::new(popover_mode),
        }
    }

    pub fn set_section(&mut self, section: Section, cx: &mut Context<Self>) {
        if self.st.section != section {
            self.st.section = section;
            cx.emit(StoreEvent::NavigationChanged);
        }
    }

    pub fn set_popover_mode(&mut self, popover: bool, cx: &mut Context<Self>) {
        if self.st.popover_mode != popover {
            self.st.popover_mode = popover;
            cx.emit(StoreEvent::PopoverToggled);
        }
    }

    pub fn select_stage(&mut self, stage_1_based: usize, cx: &mut Context<Self>) {
        self.st.select_stage(stage_1_based);
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn set_polling_rate(&mut self, hz: u16, cx: &mut Context<Self>) {
        self.st.set_polling_rate(hz);
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn toggle_independent_xy(&mut self, enable: bool, cx: &mut Context<Self>) {
        self.st.toggle_independent_xy(enable);
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn set_xy_dpi(&mut self, x: u16, y: u16, cx: &mut Context<Self>) {
        self.st.set_xy_dpi(x, y);
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn hud_dpi_tick(&mut self, stage_1_based: usize, msg: String, cx: &mut Context<Self>) {
        self.st.hud_banner = Some(msg);
        let max_s = self.st.active_profile().dpi_stages.len().max(1);
        self.st.active_profile_mut().active_stage = stage_1_based.clamp(1, max_s);
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn dismiss_hud(&mut self, cx: &mut Context<Self>) {
        self.st.hud_banner = None;
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn apply_to_hardware(&mut self, cx: &mut Context<Self>) {
        self.st.apply_to_hardware();
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn set_auto_switch(&mut self, enable: bool, cx: &mut Context<Self>) {
        self.st.auto_switch_enabled = enable;
        cx.emit(StoreEvent::DpiOrHudChanged);
    }

    pub fn select_button(&mut self, ctrl: PhysicalControl, cx: &mut Context<Self>) {
        self.st.selected_button = ctrl;
        cx.emit(StoreEvent::ButtonsChanged);
    }

    pub fn set_button_action(
        &mut self,
        ctrl: PhysicalControl,
        act: ButtonAction,
        cx: &mut Context<Self>,
    ) {
        self.st.set_button_action(ctrl, act);
        cx.emit(StoreEvent::ButtonsChanged);
    }

    pub fn set_scroll_mode(&mut self, mode: ScrollWheelMode, cx: &mut Context<Self>) {
        self.st.set_scroll_mode(mode);
        cx.emit(StoreEvent::WheelChanged);
    }

    pub fn set_scroll_dir(&mut self, dir: ScrollDirection, cx: &mut Context<Self>) {
        self.st.set_scroll_dir(dir);
        cx.emit(StoreEvent::WheelChanged);
    }

    pub fn set_wheel_speed(&mut self, mult: f64, cx: &mut Context<Self>) {
        self.st
            .active_profile_mut()
            .wheel_settings
            .software
            .vertical_speed_multiplier = SoftwareWheelSettings::sanitized_speed_multiplier(mult);
        cx.emit(StoreEvent::WheelChanged);
    }

    pub fn select_profile(&mut self, id: Uuid, cx: &mut Context<Self>) {
        self.st.select_profile(id);
        cx.emit(StoreEvent::ProfilesChanged);
    }

    pub fn add_preset(&mut self, preset: &ProfilePreset, cx: &mut Context<Self>) {
        self.st.add_preset(preset);
        cx.emit(StoreEvent::ProfilesChanged);
    }

    pub fn export_json(&mut self, cx: &mut Context<Self>) {
        self.st.export_json();
        cx.emit(StoreEvent::ProfilesChanged);
    }

    pub fn import_merge(&mut self, cx: &mut Context<Self>) {
        self.st.import_merge();
        cx.emit(StoreEvent::ProfilesChanged);
    }
}

pub struct TrayBadgeView {
    store: Entity<ViperStore>,
    _sub: Subscription,
}

impl TrayBadgeView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(ev, StoreEvent::DpiOrHudChanged | StoreEvent::ProfilesChanged) {
                cx.notify();
            }
        });
        Self { store, _sub }
    }
}

impl Render for TrayBadgeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let label = format!("Tray: {}", self.store.read(cx).st.menu_bar_preview());
        div()
            .text_xs()
            .text_color(t.muted_foreground)
            .child(label)
    }
}

pub struct SidebarView {
    store: Entity<ViperStore>,
    tray_badge: Entity<TrayBadgeView>,
    current_section: Section,
    pub render_count: usize,
    _sub: Subscription,
}

impl SidebarView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let tray_badge = cx.new(|cx| TrayBadgeView::new(store.clone(), cx));
        let current_section = store.read(cx).st.section;
        let _sub = cx.subscribe(&store, |this, st, ev: &StoreEvent, cx| {
            if matches!(ev, StoreEvent::NavigationChanged) {
                this.current_section = st.read(cx).st.section;
                cx.notify();
            }
        });
        Self {
            store,
            tray_badge,
            current_section,
            render_count: 0,
            _sub,
        }
    }
}

impl Render for SidebarView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_count += 1;
        let t = cx.theme();
        let current = self.current_section;
        let store = self.store.clone();

        v_flex()
            .w(px(210.))
            .h_full()
            .p_3()
            .gap_2()
            .bg(t.secondary)
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .text_sm()
                    .font_bold()
                    .text_color(rgb(RAZER_GREEN))
                    .child("VIPER V3 • GPUI FAST"),
            )
            .children(Section::ALL.into_iter().map(|sec| {
                let is_cur = current == sec;
                let btn = Button::new(sec.nav_id()).small().label(sec.title());
                let btn = if is_cur { btn.primary() } else { btn.ghost() };
                let st = store.clone();
                btn.on_click(move |_, _, cx| {
                    st.update(cx, |s, cx| s.set_section(sec, cx));
                })
            }))
            .child(div().mt_auto().child(self.tray_badge.clone()))
    }
}

pub struct HeaderView {
    store: Entity<ViperStore>,
    _sub: Subscription,
}

impl HeaderView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(
                ev,
                StoreEvent::NavigationChanged
                    | StoreEvent::DpiOrHudChanged
                    | StoreEvent::ProfilesChanged
            ) {
                cx.notify();
            }
        });
        Self { store, _sub }
    }
}

impl Render for HeaderView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (title, subtitle, bat) = {
            let st = &self.store.read(cx).st;
            let p = st.active_profile();
            let sub = SharedString::from(format!(
                "{} • Profile: {} • {}x{} DPI @ {} Hz",
                st.backend.backend_name(),
                p.name,
                p.active_dpi(),
                p.active_dpi_y(),
                p.polling_rate_hz
            ));
            (
                st.section.title(),
                sub,
                st.device_state.battery_percent.unwrap_or(0),
            )
        };
        let store_pop = self.store.clone();
        let store_apply = self.store.clone();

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
                            .child(title),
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
                            .on_click(move |_, _, cx| {
                                store_pop.update(cx, |s, cx| s.set_popover_mode(true, cx));
                            }),
                    )
                    .child(
                        Button::new("btn-apply")
                            .xsmall()
                            .primary()
                            .label("Apply Hardware")
                            .on_click(move |_, _, cx| {
                                store_apply.update(cx, |s, cx| s.apply_to_hardware(cx));
                            }),
                    ),
            )
    }
}

pub struct HudBannerView {
    store: Entity<ViperStore>,
    pub render_count: usize,
    _sub: Subscription,
}

impl HudBannerView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(
                ev,
                StoreEvent::DpiOrHudChanged | StoreEvent::ButtonsChanged | StoreEvent::ProfilesChanged
            ) {
                cx.notify();
            }
        });
        Self {
            store,
            render_count: 0,
            _sub,
        }
    }
}

impl Render for HudBannerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_count += 1;
        let msg = self.store.read(cx).st.hud_banner.clone();
        let Some(msg) = msg else {
            return div().into_any_element();
        };
        let t = cx.theme();
        let store = self.store.clone();
        h_flex()
            .id("hud-banner")
            .px_3()
            .py_2()
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(RAZER_GREEN))
            .bg(t.secondary)
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .font_semibold()
                    .text_color(rgb(RAZER_GREEN))
                    .child(msg),
            )
            .child(
                Button::new("hud-dismiss")
                    .xsmall()
                    .ghost()
                    .label("Dismiss")
                    .on_click(move |_, _, cx| {
                        store.update(cx, |s, cx| s.dismiss_hud(cx));
                    }),
            )
            .into_any_element()
    }
}

pub struct OverviewPanelView {
    store: Entity<ViperStore>,
    _sub: Subscription,
}

impl OverviewPanelView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(ev, StoreEvent::DpiOrHudChanged | StoreEvent::ProfilesChanged) {
                cx.notify();
            }
        });
        Self { store, _sub }
    }
}

impl Render for OverviewPanelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (bat, drain, active_x, active_y, active_stage, polling, apply_status, auto_switch, stages, samples) = {
            let st = &self.store.read(cx).st;
            let p = st.active_profile();
            let drain = st
                .battery_history
                .estimated_drain_per_hour()
                .map(|d| format!("{d:.1}% / hr"))
                .unwrap_or_else(|| "Sampling…".into());
            (
                st.device_state.battery_percent.unwrap_or(0),
                drain,
                p.active_dpi(),
                p.active_dpi_y(),
                p.active_stage,
                p.polling_rate_hz,
                st.apply_status.clone(),
                st.auto_switch_enabled,
                p.dpi_stages.clone(),
                st.battery_history
                    .samples()
                    .iter()
                    .map(|s| s.percent)
                    .collect::<Vec<u8>>(),
            )
        };
        let store_sw = self.store.clone();
        let store_btns = self.store.clone();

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
                            .child(div().text_xl().font_bold().child(format!("{active_x}x{active_y} DPI")))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted_foreground)
                                    .child(format!("Stage {active_stage} • {polling} Hz")),
                            ),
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
                            .child(div().text_lg().font_bold().child(apply_status))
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
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted_foreground)
                                    .child("Adaptive Poll: 5s visible / 30s idle"),
                            ),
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
                            .checked(auto_switch)
                            .label("Auto-switch profile per foreground app")
                            .on_click(move |on: &bool, _, cx| {
                                let v = *on;
                                store_sw.update(cx, |s, cx| s.set_auto_switch(v, cx));
                            }),
                    )
                    .child(h_flex().gap_2().children(stages.into_iter().enumerate().map(|(i, dpi)| {
                        let s = i + 1;
                        let b = Button::new(("ov-stage", s)).small().label(format!("S{s}: {dpi}"));
                        let b = if s == active_stage { b.primary() } else { b.outline() };
                        let st = store_btns.clone();
                        b.on_click(move |_, _, cx| {
                            st.update(cx, |store, cx| store.select_stage(s, cx));
                        })
                    }))),
            )
    }
}

pub struct PerformancePanelView {
    store: Entity<ViperStore>,
    dpi_slider: Entity<SliderState>,
    y_dpi_slider: Entity<SliderState>,
    _subs: Vec<Subscription>,
}

impl PerformancePanelView {
    pub fn new(store: Entity<ViperStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (x_val, y_val) = {
            let p = store.read(cx).st.active_profile();
            (p.active_dpi() as f32, p.active_dpi_y() as f32)
        };
        let dpi_slider = cx.new(|_| SliderState::new().min(100.).max(30_000.).step(50.).default_value(x_val));
        let y_dpi_slider = cx.new(|_| SliderState::new().min(100.).max(30_000.).step(50.).default_value(y_val));

        let st1 = store.clone();
        let st2 = store.clone();
        let sub_x = cx.subscribe(&dpi_slider, move |_, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(val) = ev {
                let target_x = val.start() as u16;
                st1.update(cx, |s, cx| {
                    if s.st.active_profile().active_dpi() != target_x {
                        let cur_y = s.st.active_profile().active_dpi_y();
                        s.set_xy_dpi(target_x, cur_y, cx);
                    }
                });
            }
        });
        let sub_y = cx.subscribe(&y_dpi_slider, move |_, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(val) = ev {
                let target_y = val.start() as u16;
                st2.update(cx, |s, cx| {
                    if s.st.active_profile().active_dpi_y() != target_y {
                        let cur_x = s.st.active_profile().active_dpi();
                        s.set_xy_dpi(cur_x, target_y, cx);
                    }
                });
            }
        });
        let sub_store = cx.subscribe_in(&store, window, |this, st, ev: &StoreEvent, window, cx| {
            if matches!(ev, StoreEvent::DpiOrHudChanged | StoreEvent::ProfilesChanged) {
                let (x, y) = {
                    let p = st.read(cx).st.active_profile();
                    (p.active_dpi() as f32, p.active_dpi_y() as f32)
                };
                if (this.dpi_slider.read(cx).value().start() - x).abs() > f32::EPSILON {
                    this.dpi_slider.update(cx, |s, cx| s.set_value(x, window, cx));
                }
                if (this.y_dpi_slider.read(cx).value().start() - y).abs() > f32::EPSILON {
                    this.y_dpi_slider.update(cx, |s, cx| s.set_value(y, window, cx));
                }
                cx.notify();
            }
        });

        Self {
            store,
            dpi_slider,
            y_dpi_slider,
            _subs: vec![sub_x, sub_y, sub_store],
        }
    }
}

impl Render for PerformancePanelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (xs, ys, active_stage, polling, indep, active_x, active_y) = {
            let st = &self.store.read(cx).st;
            let p = st.active_profile();
            (
                p.dpi_stages.clone(),
                p.resolved_dpi_stages_y(),
                p.active_stage,
                p.polling_rate_hz,
                st.independent_xy,
                p.active_dpi(),
                p.active_dpi_y(),
            )
        };
        let max_dpi = xs.iter().chain(ys.iter()).copied().max().unwrap_or(3200).max(1600) as f32;
        let store_xy = self.store.clone();
        let store_stages = self.store.clone();
        let store_hz = self.store.clone();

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
                                    .checked(indep)
                                    .label("Independent X / Y Axis DPI")
                                    .on_click(move |on: &bool, _, cx| {
                                        let v = *on;
                                        store_xy.update(cx, |s, cx| s.toggle_independent_xy(v, cx));
                                    }),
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
                                let col_x = if i + 1 == active_stage {
                                    rgb(RAZER_GREEN)
                                } else {
                                    rgb(0x526071)
                                };
                                v_flex()
                                    .flex_1()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .items_end()
                                            .gap_1()
                                            .child(div().w(px(18.)).h(px(hx)).rounded(px(3.)).bg(col_x))
                                            .when(indep, |el| {
                                                el.child(
                                                    div()
                                                        .w(px(18.))
                                                        .h(px(hy))
                                                        .rounded(px(3.))
                                                        .bg(rgb(0x3B82F6)),
                                                )
                                            }),
                                    )
                                    .child(div().text_xs().child(format!("S{}:{}", i + 1, xs[i])))
                            })),
                    )
                    .child(h_flex().gap_2().children((1..=xs.len()).map(|s| {
                        let b = Button::new(("perf-stage", s)).small().label(format!("Stage {s}"));
                        let b = if s == active_stage { b.primary() } else { b.outline() };
                        let st = store_stages.clone();
                        b.on_click(move |_, _, cx| {
                            st.update(cx, |store, cx| store.select_stage(s, cx));
                        })
                    })))
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(div().w(px(110.)).text_sm().child(format!("X DPI: {active_x}")))
                            .child(div().flex_1().child(Slider::new(&self.dpi_slider).horizontal())),
                    )
                    .when(indep, |el| {
                        el.child(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .child(div().w(px(110.)).text_sm().child(format!("Y DPI: {active_y}")))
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
                        let b = Button::new(("perf-hz", hz as usize))
                            .small()
                            .label(format!("{hz} Hz"));
                        let b = if polling == hz { b.primary() } else { b.outline() };
                        let st = store_hz.clone();
                        b.on_click(move |_, _, cx| {
                            st.update(cx, |store, cx| store.set_polling_rate(hz, cx));
                        })
                    }))),
            )
    }
}

pub struct ButtonsPanelView {
    store: Entity<ViperStore>,
    _sub: Subscription,
}

impl ButtonsPanelView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(ev, StoreEvent::ButtonsChanged | StoreEvent::ProfilesChanged) {
                cx.notify();
            }
        });
        Self { store, _sub }
    }
}

impl Render for ButtonsPanelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (border_col, sec_col, muted_fg) = {
            let t = cx.theme();
            (t.border, t.secondary, t.muted_foreground)
        };
        let (sel, warnings, cur_action) = {
            let st = &self.store.read(cx).st;
            let sel = st.selected_button;
            let warnings = st.button_warnings();
            let act = st
                .active_profile()
                .button_mappings
                .get(&sel)
                .cloned()
                .unwrap_or(ButtonAction::Passthrough);
            (sel, warnings, act)
        };

        let store = self.store.clone();
        let zone_btn = |ctrl: PhysicalControl, label: &'static str, idx: usize| {
            let b = Button::new(("zone-ctrl", idx)).xsmall().label(label);
            let b = if sel == ctrl { b.primary() } else { b.outline() };
            let st = store.clone();
            b.on_click(move |_, _, cx| {
                st.update(cx, |s, cx| s.select_button(ctrl, cx));
            })
        };

        let s_pass = self.store.clone();
        let s_dis = self.store.clone();
        let s_ndpi = self.store.clone();
        let s_lmb = self.store.clone();
        let s_sc = self.store.clone();

        v_flex()
            .gap_3()
            .when(warnings > 0, |el| {
                el.child(
                    div()
                        .p_2()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(rgb(0xEF4444))
                        .child("Safety Warning: keep at least one Left and one Right click action, or use Ctrl+Opt+Cmd+R."),
                )
            })
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(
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
                                    .child(zone_btn(PhysicalControl::LeftClick, "LMB", 0))
                                    .child(zone_btn(PhysicalControl::WheelClick, "WHL", 1))
                                    .child(zone_btn(PhysicalControl::RightClick, "RMB", 2)),
                            )
                            .child(zone_btn(PhysicalControl::DpiButton, "DPI", 3))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(zone_btn(PhysicalControl::SideButton2, "S2 Fwd", 4))
                                    .child(zone_btn(PhysicalControl::SideButton1, "S1 Back", 5)),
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
                                Button::new("act-pass").xsmall().outline().label("Passthrough").on_click(move |_, _, cx| {
                                    s_pass.update(cx, |s, cx| s.set_button_action(sel, ButtonAction::Passthrough, cx));
                                }),
                                Button::new("act-dis").xsmall().outline().label("Disabled").on_click(move |_, _, cx| {
                                    s_dis.update(cx, |s, cx| s.set_button_action(sel, ButtonAction::Disabled, cx));
                                }),
                                Button::new("act-ndpi").xsmall().outline().label("Next DPI").on_click(move |_, _, cx| {
                                    s_ndpi.update(cx, |s, cx| s.set_button_action(sel, ButtonAction::NextDpiStage, cx));
                                }),
                                Button::new("act-lmb").xsmall().outline().label("Left Click").on_click(move |_, _, cx| {
                                    s_lmb.update(cx, |s, cx| {
                                        s.set_button_action(sel, ButtonAction::MouseButton(MouseButtonTarget::Left), cx)
                                    });
                                }),
                            ]))
                            .child(div().text_xs().text_color(muted_fg).child("macOS Shortcut Presets"))
                            .child(h_flex().gap_2().flex_wrap().children(
                                ViperState::shortcuts().iter().enumerate().take(6).map(|(i, pr)| {
                                    let sc = pr.shortcut;
                                    let st = s_sc.clone();
                                    Button::new(("sc-preset", i))
                                        .xsmall()
                                        .outline()
                                        .label(format!("{} ({})", pr.title, sc.display_name()))
                                        .on_click(move |_, _, cx| {
                                            st.update(cx, |s, cx| {
                                                s.set_button_action(sel, ButtonAction::KeyboardShortcut(sc), cx)
                                            });
                                        })
                                }),
                            )),
                    ),
            )
    }
}

pub struct WheelPanelView {
    store: Entity<ViperStore>,
    wheel_slider: Entity<SliderState>,
    _subs: Vec<Subscription>,
}

impl WheelPanelView {
    pub fn new(store: Entity<ViperStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let val = store
            .read(cx)
            .st
            .active_profile()
            .wheel_settings
            .software
            .vertical_speed_multiplier as f32;
        let wheel_slider = cx.new(|_| SliderState::new().min(0.25).max(3.0).step(0.05).default_value(val));
        let st1 = store.clone();
        let sub_w = cx.subscribe(&wheel_slider, move |_, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(val) = ev {
                let target = SoftwareWheelSettings::sanitized_speed_multiplier(val.start() as f64);
                st1.update(cx, |s, cx| {
                    if (s.st.active_profile().wheel_settings.software.vertical_speed_multiplier - target).abs() > 1e-6 {
                        s.set_wheel_speed(target, cx);
                    }
                });
            }
        });
        let sub_store = cx.subscribe_in(&store, window, |this, st, ev: &StoreEvent, window, cx| {
            if matches!(ev, StoreEvent::WheelChanged | StoreEvent::ProfilesChanged) {
                let speed = st
                    .read(cx)
                    .st
                    .active_profile()
                    .wheel_settings
                    .software
                    .vertical_speed_multiplier as f32;
                if (this.wheel_slider.read(cx).value().start() - speed).abs() > 1e-4 {
                    this.wheel_slider.update(cx, |s, cx| s.set_value(speed, window, cx));
                }
                cx.notify();
            }
        });
        Self {
            store,
            wheel_slider,
            _subs: vec![sub_w, sub_store],
        }
    }
}

impl Render for WheelPanelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (hw_mode, dir, speed) = {
            let p = self.store.read(cx).st.active_profile();
            (
                p.wheel_settings.hardware.scroll_mode.unwrap_or(ScrollWheelMode::Tactile),
                p.wheel_settings.software.scroll_direction,
                p.wheel_settings.software.vertical_speed_multiplier,
            )
        };
        let store_m = self.store.clone();
        let store_d = self.store.clone();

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
                        let st = store_m.clone();
                        b.on_click(move |_, _, cx| {
                            st.update(cx, |s, cx| s.set_scroll_mode(m, cx));
                        })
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
                        let st = store_d.clone();
                        b.on_click(move |_, _, cx| {
                            st.update(cx, |s, cx| s.set_scroll_dir(d, cx));
                        })
                    })))
                    .child(Slider::new(&self.wheel_slider).horizontal()),
            )
    }
}

pub struct ProfilesPanelView {
    store: Entity<ViperStore>,
    _sub: Subscription,
}

impl ProfilesPanelView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(ev, StoreEvent::ProfilesChanged) {
                cx.notify();
            }
        });
        Self { store, _sub }
    }
}

impl Render for ProfilesPanelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (active_id, profiles) = {
            let st = &self.store.read(cx).st;
            (st.active_profile().id, st.bundle.profiles.clone())
        };
        let store_act = self.store.clone();
        let store_add = self.store.clone();
        let store_exp = self.store.clone();
        let store_imp = self.store.clone();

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
                        let btn = Button::new(("prof-act", i))
                            .xsmall()
                            .label(if is_act { "Active" } else { "Activate" });
                        let btn = if is_act { btn.primary() } else { btn.outline() };
                        let st = store_act.clone();
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(div().text_sm().child(format!(
                                "{} — {} DPI @ {} Hz",
                                pr.name, pr.active_dpi(), pr.polling_rate_hz
                            )))
                            .child(btn.on_click(move |_, _, cx| {
                                st.update(cx, |s, cx| s.select_profile(pid, cx));
                            }))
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
                    .child(h_flex().gap_2().flex_wrap().children(
                        ProfilePreset::all().into_iter().enumerate().map(|(i, pr)| {
                            let st = store_add.clone();
                            Button::new(("add-pr", i))
                                .xsmall()
                                .outline()
                                .label(pr.name)
                                .on_click(move |_, _, cx| {
                                    st.update(cx, |s, cx| s.add_preset(&pr, cx));
                                })
                        }),
                    ))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("export-json")
                                    .xsmall()
                                    .outline()
                                    .label("Export JSON")
                                    .on_click(move |_, _, cx| {
                                        store_exp.update(cx, |s, cx| s.export_json(cx));
                                    }),
                            )
                            .child(
                                Button::new("import-json")
                                    .xsmall()
                                    .outline()
                                    .label("Merge Import")
                                    .on_click(move |_, _, cx| {
                                        store_imp.update(cx, |s, cx| s.import_merge(cx));
                                    }),
                            ),
                    ),
            )
    }
}

pub struct DiagnosticsPanelView {
    scroll_handle: VirtualListScrollHandle,
    item_sizes: Rc<Vec<Size<Pixels>>>,
    capture_log: Rc<Vec<state::CaptureEntry>>,
    last_report_hex: String,
    pub render_count: usize,
    _sub: Subscription,
}

impl DiagnosticsPanelView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let (capture_log, last_report_hex) = {
            let st = &store.read(cx).st;
            (st.capture_log.clone(), st.last_report_hex.clone())
        };
        let count = capture_log.len();
        let item_sizes = Rc::new(vec![size(px(720.), px(26.)); count]);
        // Only invalidate diagnostics panel on profile/capture-level events; DPI/HUD ticks leave this subtree retained.
        let _sub = cx.subscribe(&store, |this, st, ev: &StoreEvent, cx| {
            if matches!(ev, StoreEvent::ProfilesChanged) {
                let s = &st.read(cx).st;
                this.capture_log = s.capture_log.clone();
                this.last_report_hex = s.last_report_hex.clone();
                cx.notify();
            }
        });
        Self {
            scroll_handle: VirtualListScrollHandle::new(),
            item_sizes,
            capture_log,
            last_report_hex,
            render_count: 0,
            _sub,
        }
    }
}

impl Render for DiagnosticsPanelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_count += 1;
        let t = cx.theme();
        let log = self.capture_log.clone();
        let report_hex = self.last_report_hex.clone();
        let count = log.len();
        let item_sizes = self.item_sizes.clone();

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
                    .child(div().text_xs().text_color(t.muted_foreground).child(report_hex)),
            )
            .child(
                div()
                    .font_semibold()
                    .child(format!("Live Input Tap Stream ({count} events — v_virtual_list)")),
            )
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

pub struct PopoverView {
    store: Entity<ViperStore>,
    _sub: Subscription,
}

impl PopoverView {
    pub fn new(store: Entity<ViperStore>, cx: &mut Context<Self>) -> Self {
        let _sub = cx.subscribe(&store, |_, _, ev: &StoreEvent, cx| {
            if matches!(
                ev,
                StoreEvent::DpiOrHudChanged | StoreEvent::ProfilesChanged | StoreEvent::PopoverToggled
            ) {
                cx.notify();
            }
        });
        Self { store, _sub }
    }
}

impl Render for PopoverView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (bat, active_stage, active_dpi, stages, polling, profiles) = {
            let st = &self.store.read(cx).st;
            let p = st.active_profile();
            let profs: Vec<(Uuid, String, bool)> = st
                .bundle
                .profiles
                .iter()
                .map(|x| (x.id, x.name.clone(), x.id == p.id))
                .collect();
            (
                st.device_state.battery_percent.unwrap_or(0),
                p.active_stage,
                p.active_dpi(),
                p.dpi_stages.clone(),
                p.polling_rate_hz,
                profs,
            )
        };
        let store_stage = self.store.clone();
        let store_hz = self.store.clone();
        let store_prof = self.store.clone();
        let store_full = self.store.clone();
        let store_apply = self.store.clone();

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
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(Tag::secondary().child("1532:00B8"))
                            .child(div().font_bold().child("Viper V3 HS")),
                    )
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
                    .child(
                        div()
                            .text_sm()
                            .text_color(t.muted_foreground)
                            .child(format!("DPI Stages ({active_dpi} DPI)")),
                    )
                    .child(h_flex().gap_2().children(stages.into_iter().enumerate().map(|(i, dpi)| {
                        let s = i + 1;
                        let btn = Button::new(("pop-stage", s)).xsmall().label(format!("{dpi}"));
                        let btn = if s == active_stage { btn.primary() } else { btn.outline() };
                        let st = store_stage.clone();
                        btn.on_click(move |_, _, cx| {
                            st.update(cx, |store, cx| store.select_stage(s, cx));
                        })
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
                        let btn = Button::new(("pop-hz", hz as usize))
                            .xsmall()
                            .label(format!("{hz} Hz"));
                        let btn = if polling == hz { btn.primary() } else { btn.outline() };
                        let st = store_hz.clone();
                        btn.on_click(move |_, _, cx| {
                            st.update(cx, |store, cx| store.set_polling_rate(hz, cx));
                        })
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
                        let st = store_prof.clone();
                        btn.on_click(move |_, _, cx| {
                            st.update(cx, |store, cx| store.select_profile(pid, cx));
                        })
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
                            .on_click(move |_, _, cx| {
                                store_full.update(cx, |s, cx| s.set_popover_mode(false, cx));
                            }),
                    )
                    .child(
                        Button::new("pop-apply")
                            .xsmall()
                            .primary()
                            .label("Apply")
                            .on_click(move |_, _, cx| {
                                store_apply.update(cx, |s, cx| s.apply_to_hardware(cx));
                            }),
                    ),
            )
    }
}

pub struct ViperFastRoot {
    pub store: Entity<ViperStore>,
    pub sidebar: Entity<SidebarView>,
    pub header: Entity<HeaderView>,
    pub hud: Entity<HudBannerView>,
    pub overview: Entity<OverviewPanelView>,
    pub performance: Entity<PerformancePanelView>,
    pub buttons: Entity<ButtonsPanelView>,
    pub wheel: Entity<WheelPanelView>,
    pub profiles: Entity<ProfilesPanelView>,
    pub diagnostics: Entity<DiagnosticsPanelView>,
    pub popover: Entity<PopoverView>,
    popover_mode: bool,
    section: Section,
    pub render_count: usize,
    _sub: Subscription,
}

impl ViperFastRoot {
    pub fn new(popover_mode: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = cx.new(|_| ViperStore::new(popover_mode));
        let (cached_pop, cached_sec) = {
            let st = &store.read(cx).st;
            (st.popover_mode, st.section)
        };
        let sidebar = cx.new(|cx| SidebarView::new(store.clone(), cx));
        let header = cx.new(|cx| HeaderView::new(store.clone(), cx));
        let hud = cx.new(|cx| HudBannerView::new(store.clone(), cx));
        let overview = cx.new(|cx| OverviewPanelView::new(store.clone(), cx));
        let performance = cx.new(|cx| PerformancePanelView::new(store.clone(), window, cx));
        let buttons = cx.new(|cx| ButtonsPanelView::new(store.clone(), cx));
        let wheel = cx.new(|cx| WheelPanelView::new(store.clone(), window, cx));
        let profiles = cx.new(|cx| ProfilesPanelView::new(store.clone(), cx));
        let diagnostics = cx.new(|cx| DiagnosticsPanelView::new(store.clone(), cx));
        let popover = cx.new(|cx| PopoverView::new(store.clone(), cx));

        // Root only re-renders when active section changes or popover toggles.
        let _sub = cx.subscribe(&store, |this, st, ev: &StoreEvent, cx| {
            if matches!(
                ev,
                StoreEvent::NavigationChanged | StoreEvent::PopoverToggled
            ) {
                let s = &st.read(cx).st;
                this.popover_mode = s.popover_mode;
                this.section = s.section;
                cx.notify();
            }
        });

        Self {
            store,
            sidebar,
            header,
            hud,
            overview,
            performance,
            buttons,
            wheel,
            profiles,
            diagnostics,
            popover,
            popover_mode: cached_pop,
            section: cached_sec,
            render_count: 0,
            _sub,
        }
    }
}

impl Render for ViperFastRoot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_count += 1;
        if self.popover_mode {
            return self.popover.clone().into_any_element();
        }
        let t = cx.theme();

        h_flex()
            .id("cc-root")
            .test_support()
            .size_full()
            .bg(t.background)
            .text_color(t.foreground)
            .child(self.sidebar.clone())
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p_4()
                    .gap_3()
                    .child(self.header.clone())
                    .child(self.hud.clone())
                    .child(match self.section {
                        Section::Overview => self.overview.clone().into_any_element(),
                        Section::Performance => self.performance.clone().into_any_element(),
                        Section::Buttons => self.buttons.clone().into_any_element(),
                        Section::Wheel => self.wheel.clone().into_any_element(),
                        Section::Profiles => self.profiles.clone().into_any_element(),
                        Section::Diagnostics => self.diagnostics.clone().into_any_element(),
                    }),
            )
            .into_any_element()
    }
}
