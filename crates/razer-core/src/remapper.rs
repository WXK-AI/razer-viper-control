use crate::models::{ButtonAction, KeyboardShortcut, MouseButtonTarget, PhysicalControl, SoftwareWheelSettings};
use std::collections::BTreeMap;

/// Synthetic CGEventSource user-data tag to prevent feedback loops.
pub const SYNTHETIC_MARKER: i64 = 0x525A_524D_5045;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemapButtonOutcome {
    PassThrough,
    Consume,
    PostMouse { target: MouseButtonTarget, is_down: bool },
    PostMouseDrag(MouseButtonTarget),
    FireOneShot(ButtonAction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonEventKind {
    Down,
    Drag,
    Up,
}

#[derive(Debug, Clone, Default)]
pub struct ScrollDeltaScaler {
    accumulator: f64,
}

impl ScrollDeltaScaler {
    pub fn reset(&mut self) {
        self.accumulator = 0.0;
    }

    #[inline]
    pub fn scale(&mut self, raw_delta: i64, multiplier: f64, invert: bool) -> i64 {
        if raw_delta == 0 {
            return 0;
        }
        let safe_mult = SoftwareWheelSettings::sanitized_speed_multiplier(multiplier);
        let mut scaled = (raw_delta as f64) * safe_mult;
        if invert {
            scaled = -scaled;
        }
        if !scaled.is_finite() || scaled == 0.0 {
            return 0;
        }
        if self.accumulator != 0.0 && (self.accumulator > 0.0) != (scaled > 0.0) {
            self.accumulator = 0.0;
        }
        self.accumulator += scaled;
        let emitted = self.accumulator.trunc() as i64;
        if emitted != 0 {
            self.accumulator -= emitted as f64;
        }
        emitted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollAxisValues {
    pub line: i64,
    pub point: i64,
    pub fixed_pt: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollAxisPair {
    pub axis1: ScrollAxisValues,
    pub axis2: ScrollAxisValues,
}

#[derive(Debug, Clone)]
pub struct ScrollActionThrottle {
    pub minimum_interval_sec: f64,
    last_fire_time: Option<f64>,
    last_direction: Option<i8>,
}

impl Default for ScrollActionThrottle {
    fn default() -> Self {
        Self::new(0.060)
    }
}

impl ScrollActionThrottle {
    pub const fn new(minimum_interval_sec: f64) -> Self {
        Self {
            minimum_interval_sec,
            last_fire_time: None,
            last_direction: None,
        }
    }

    pub fn reset(&mut self) {
        self.last_fire_time = None;
        self.last_direction = None;
    }

    pub fn should_fire(&mut self, direction: i32, now_sec: f64) -> bool {
        let dir = if direction >= 0 { 1 } else { -1 };
        if let Some(prev) = self.last_direction
            && prev != dir
        {
            self.last_direction = Some(dir);
            self.last_fire_time = Some(now_sec);
            return true;
        }
        if let Some(prev_t) = self.last_fire_time
            && now_sec - prev_t < self.minimum_interval_sec
        {
            return false;
        }
        self.last_direction = Some(dir);
        self.last_fire_time = Some(now_sec);
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HeldButtonRecord {
    consumed_physical: bool,
    mouse_target: Option<MouseButtonTarget>,
}

/// Fixed-slot lookup & reference-counted synthetic mouse button tracker.
/// Zero heap allocations on the steady-state dispatch path once constructed.
#[derive(Debug, Clone, Default)]
pub struct ButtonRemapSession {
    held: [Option<HeldButtonRecord>; 9],
    target_refcounts: [u8; 5],
}

impl ButtonRemapSession {
    #[inline]
    const fn control_idx(c: PhysicalControl) -> usize {
        match c {
            PhysicalControl::LeftClick => 0,
            PhysicalControl::RightClick => 1,
            PhysicalControl::MiddleClick => 2,
            PhysicalControl::SideButton1 => 3,
            PhysicalControl::SideButton2 => 4,
            PhysicalControl::DpiButton => 5,
            PhysicalControl::WheelUp => 6,
            PhysicalControl::WheelDown => 7,
            PhysicalControl::WheelClick => 8,
        }
    }

    #[inline]
    const fn target_idx(t: MouseButtonTarget) -> usize {
        match t {
            MouseButtonTarget::Left => 0,
            MouseButtonTarget::Right => 1,
            MouseButtonTarget::Middle => 2,
            MouseButtonTarget::Side1 => 3,
            MouseButtonTarget::Side2 => 4,
        }
    }

    pub fn is_holding(&self, c: PhysicalControl) -> bool {
        self.held[Self::control_idx(c)].is_some()
    }

    pub fn release_all_held_outputs(&mut self) -> Vec<MouseButtonTarget> {
        let mut released = Vec::new();
        for (i, t) in MouseButtonTarget::ALL.into_iter().enumerate() {
            if self.target_refcounts[i] > 0 {
                released.push(t);
            }
            self.target_refcounts[i] = 0;
        }
        self.held.fill(None);
        released
    }

    pub fn handle(
        &mut self,
        control: PhysicalControl,
        kind: ButtonEventKind,
        mappings: &BTreeMap<PhysicalControl, ButtonAction>,
    ) -> RemapButtonOutcome {
        let idx = Self::control_idx(control);
        match kind {
            ButtonEventKind::Down => {
                if let Some(existing) = &self.held[idx] {
                    return if existing.consumed_physical {
                        RemapButtonOutcome::Consume
                    } else {
                        RemapButtonOutcome::PassThrough
                    };
                }
                let action = resolve_button_action(control, mappings);
                match action {
                    ButtonAction::Passthrough => {
                        self.held[idx] = Some(HeldButtonRecord {
                            consumed_physical: false,
                            mouse_target: None,
                        });
                        RemapButtonOutcome::PassThrough
                    }
                    ButtonAction::Disabled => {
                        self.held[idx] = Some(HeldButtonRecord {
                            consumed_physical: true,
                            mouse_target: None,
                        });
                        RemapButtonOutcome::Consume
                    }
                    ButtonAction::MouseButton(target) => {
                        self.held[idx] = Some(HeldButtonRecord {
                            consumed_physical: true,
                            mouse_target: Some(target),
                        });
                        let ti = Self::target_idx(target);
                        let prev = self.target_refcounts[ti];
                        self.target_refcounts[ti] = prev.saturating_add(1);
                        if prev > 0 {
                            RemapButtonOutcome::Consume
                        } else {
                            RemapButtonOutcome::PostMouse {
                                target,
                                is_down: true,
                            }
                        }
                    }
                    other => {
                        self.held[idx] = Some(HeldButtonRecord {
                            consumed_physical: true,
                            mouse_target: None,
                        });
                        RemapButtonOutcome::FireOneShot(other)
                    }
                }
            }
            ButtonEventKind::Drag => {
                let Some(record) = &self.held[idx] else {
                    return RemapButtonOutcome::PassThrough;
                };
                if let Some(target) = record.mouse_target {
                    RemapButtonOutcome::PostMouseDrag(target)
                } else if record.consumed_physical {
                    RemapButtonOutcome::Consume
                } else {
                    RemapButtonOutcome::PassThrough
                }
            }
            ButtonEventKind::Up => {
                let Some(record) = self.held[idx].take() else {
                    return RemapButtonOutcome::PassThrough;
                };
                if let Some(target) = record.mouse_target {
                    let ti = Self::target_idx(target);
                    let next = self.target_refcounts[ti].saturating_sub(1);
                    self.target_refcounts[ti] = next;
                    if next > 0 {
                        RemapButtonOutcome::Consume
                    } else {
                        RemapButtonOutcome::PostMouse {
                            target,
                            is_down: false,
                        }
                    }
                } else if record.consumed_physical {
                    RemapButtonOutcome::Consume
                } else {
                    RemapButtonOutcome::PassThrough
                }
            }
        }
    }
}

#[inline]
pub fn resolve_button_action(
    control: PhysicalControl,
    mappings: &BTreeMap<PhysicalControl, ButtonAction>,
) -> ButtonAction {
    if let Some(direct) = mappings.get(&control)
        && *direct != ButtonAction::Passthrough
    {
        return direct.clone();
    }
    match control {
        PhysicalControl::WheelClick => mappings
            .get(&PhysicalControl::MiddleClick)
            .cloned()
            .unwrap_or(ButtonAction::Passthrough),
        PhysicalControl::MiddleClick => mappings
            .get(&PhysicalControl::WheelClick)
            .cloned()
            .unwrap_or(ButtonAction::Passthrough),
        _ => ButtonAction::Passthrough,
    }
}

#[inline]
pub fn matches_shortcut(shortcut: &KeyboardShortcut, key_code: u16, modifier_flags: u64) -> bool {
    if key_code != shortcut.key_code {
        return false;
    }
    let masked = modifier_flags & 0x001F_FFFF;
    let required = shortcut.modifier_flags & 0x001F_FFFF;
    (masked & required) == required
}

#[inline]
pub fn scale_passthrough_scroll(
    axis1: ScrollAxisValues,
    axis2: ScrollAxisValues,
    v_line: &mut ScrollDeltaScaler,
    v_point: &mut ScrollDeltaScaler,
    h_line: &mut ScrollDeltaScaler,
    h_point: &mut ScrollDeltaScaler,
    nh_line: &mut ScrollDeltaScaler,
    nh_point: &mut ScrollDeltaScaler,
    multiplier: f64,
    invert: bool,
    convert_vertical_to_horizontal: bool,
) -> ScrollAxisPair {
    let safe_mult = SoftwareWheelSettings::sanitized_speed_multiplier(multiplier);
    let scale_fixed = |raw: f64| -> f64 {
        if raw == 0.0 {
            return 0.0;
        }
        let mut s = raw * safe_mult;
        if invert {
            s = -s;
        }
        if s.is_finite() { s } else { 0.0 }
    };
    let native_h = ScrollAxisValues {
        line: nh_line.scale(axis2.line, safe_mult, invert),
        point: nh_point.scale(axis2.point, safe_mult, invert),
        fixed_pt: scale_fixed(axis2.fixed_pt),
    };
    if convert_vertical_to_horizontal {
        let conv = ScrollAxisValues {
            line: h_line.scale(axis1.line, safe_mult, invert),
            point: h_point.scale(axis1.point, safe_mult, invert),
            fixed_pt: scale_fixed(axis1.fixed_pt),
        };
        ScrollAxisPair {
            axis1: ScrollAxisValues::default(),
            axis2: ScrollAxisValues {
                line: conv.line + native_h.line,
                point: conv.point + native_h.point,
                fixed_pt: conv.fixed_pt + native_h.fixed_pt,
            },
        }
    } else {
        ScrollAxisPair {
            axis1: ScrollAxisValues {
                line: v_line.scale(axis1.line, safe_mult, invert),
                point: v_point.scale(axis1.point, safe_mult, invert),
                fixed_pt: scale_fixed(axis1.fixed_pt),
            },
            axis2: native_h,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerDecision {
    AllowRecovery,
    Trip,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TapDisableCircuitBreaker {
    disable_times: Vec<f64>,
    is_open: bool,
}

impl Default for TapDisableCircuitBreaker {
    fn default() -> Self {
        Self::new()
    }
}

impl TapDisableCircuitBreaker {
    const WINDOW_SEC: f64 = 10.0;
    const TRIP_COUNT: usize = 3;

    pub fn new() -> Self {
        Self {
            disable_times: Vec::with_capacity(4),
            is_open: false,
        }
    }

    pub const fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn record_disable(&mut self, time_sec: f64) -> CircuitBreakerDecision {
        if self.is_open {
            return CircuitBreakerDecision::Trip;
        }
        self.disable_times
            .retain(|&t| time_sec - t < Self::WINDOW_SEC);
        self.disable_times.push(time_sec);
        if self.disable_times.len() >= Self::TRIP_COUNT {
            self.is_open = true;
            CircuitBreakerDecision::Trip
        } else {
            CircuitBreakerDecision::AllowRecovery
        }
    }

    pub fn reset(&mut self) {
        self.disable_times.clear();
        self.is_open = false;
    }
}
