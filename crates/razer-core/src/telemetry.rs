use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceRemovalMonitoringStatus {
    Inactive,
    Active,
    Failed,
}

pub struct AdaptivePollPolicy;

impl AdaptivePollPolicy {
    pub const ACTIVE_INTERVAL_SEC: u64 = 5;
    pub const IDLE_INTERVAL_SEC: u64 = 30;

    pub const fn interval_seconds(
        is_connected: bool,
        is_ui_visible: bool,
        removal_status: DeviceRemovalMonitoringStatus,
        has_pending_auto_apply: bool,
    ) -> u64 {
        if is_connected
            && !is_ui_visible
            && matches!(removal_status, DeviceRemovalMonitoringStatus::Active)
            && !has_pending_auto_apply
        {
            Self::IDLE_INTERVAL_SEC
        } else {
            Self::ACTIVE_INTERVAL_SEC
        }
    }

    pub fn cadence_description(interval_sec: u64) -> &'static str {
        if interval_sec >= Self::IDLE_INTERVAL_SEC {
            "30s (power-saving idle)"
        } else {
            "5s (active)"
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatterySample {
    pub timestamp_sec: f64_wrapper::Timestamp,
    pub percent: u8,
    pub is_charging: bool,
}

mod f64_wrapper {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Timestamp(pub i64);
}

pub use f64_wrapper::Timestamp;

/// Bounded ring-buffer store for 24h battery telemetry and drain rate estimation.
#[derive(Debug, Clone)]
pub struct BatteryHistoryStore {
    pub max_samples: usize,
    pub min_unchanged_interval_sec: i64,
    samples: VecDeque<BatterySample>,
}

impl Default for BatteryHistoryStore {
    fn default() -> Self {
        Self::new(60, 60)
    }
}

impl BatteryHistoryStore {
    pub const DEFAULT_MAX_SAMPLES: usize = 60;
    pub const MIN_DRAIN_ESTIMATE_SPAN_SEC: i64 = 300;

    pub fn new(max_samples: usize, min_unchanged_interval_sec: i64) -> Self {
        let cap = max_samples.max(1);
        Self {
            max_samples: cap,
            min_unchanged_interval_sec: min_unchanged_interval_sec.max(0),
            samples: VecDeque::with_capacity(cap),
        }
    }

    pub fn samples(&self) -> &VecDeque<BatterySample> {
        &self.samples
    }

    pub fn record(&mut self, percent: u8, is_charging: bool, timestamp_sec: i64) {
        let clamped = percent.min(100);
        if let Some(last) = self.samples.back() {
            let unchanged = last.percent == clamped && last.is_charging == is_charging;
            let elapsed = timestamp_sec - last.timestamp_sec.0;
            if unchanged && elapsed < self.min_unchanged_interval_sec {
                return;
            }
        }
        if self.samples.len() >= self.max_samples {
            self.samples.pop_front();
        }
        self.samples.push_back(BatterySample {
            timestamp_sec: Timestamp(timestamp_sec),
            percent: clamped,
            is_charging,
        });
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }

    /// Estimates %/hr drain over trailing contiguous non-charging run >= 5 min.
    pub fn estimated_drain_per_hour(&self) -> Option<f64> {
        let mut newest: Option<BatterySample> = None;
        let mut oldest: Option<BatterySample> = None;
        let mut count = 0usize;

        for s in self.samples.iter().rev() {
            if s.is_charging {
                break;
            }
            if newest.is_none() {
                newest = Some(*s);
            }
            oldest = Some(*s);
            count += 1;
        }
        if count < 2 {
            return None;
        }
        let newest = newest?;
        let oldest = oldest?;
        let elapsed = newest.timestamp_sec.0 - oldest.timestamp_sec.0;
        if elapsed < Self::MIN_DRAIN_ESTIMATE_SPAN_SEC {
            return None;
        }
        let drop = (oldest.percent as i32) - (newest.percent as i32);
        if drop <= 0 {
            return None;
        }
        Some((drop as f64) / (elapsed as f64 / 3600.0))
    }
}
