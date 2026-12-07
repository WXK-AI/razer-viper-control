use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PhysicalControl {
    LeftClick,
    RightClick,
    MiddleClick,
    SideButton1,
    SideButton2,
    DpiButton,
    WheelUp,
    WheelDown,
    WheelClick,
}

impl PhysicalControl {
    pub const ALL: [Self; 9] = [
        Self::LeftClick,
        Self::RightClick,
        Self::MiddleClick,
        Self::SideButton1,
        Self::SideButton2,
        Self::DpiButton,
        Self::WheelUp,
        Self::WheelDown,
        Self::WheelClick,
    ];

    /// Controls exposed in the UI (middle click shares button 2 with wheel click).
    pub const ASSIGNABLE: [Self; 8] = [
        Self::LeftClick,
        Self::RightClick,
        Self::SideButton1,
        Self::SideButton2,
        Self::DpiButton,
        Self::WheelUp,
        Self::WheelDown,
        Self::WheelClick,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::LeftClick => "Left Click",
            Self::RightClick => "Right Click",
            Self::MiddleClick => "Middle Click",
            Self::SideButton1 => "Side Button 1",
            Self::SideButton2 => "Side Button 2",
            Self::DpiButton => "DPI / Top Button",
            Self::WheelUp => "Wheel Up",
            Self::WheelDown => "Wheel Down",
            Self::WheelClick => "Wheel Click",
        }
    }

    pub fn default_mappings() -> BTreeMap<PhysicalControl, ButtonAction> {
        Self::ASSIGNABLE
            .into_iter()
            .map(|c| (c, ButtonAction::Passthrough))
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MouseButtonTarget {
    Left,
    Right,
    Middle,
    Side1,
    Side2,
}

impl MouseButtonTarget {
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Right,
        Self::Middle,
        Self::Side1,
        Self::Side2,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Left => "Left Click",
            Self::Right => "Right Click",
            Self::Middle => "Middle Click",
            Self::Side1 => "Side Button 1",
            Self::Side2 => "Side Button 2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardShortcut {
    pub key_code: u16,
    pub modifier_flags: u64,
}

impl KeyboardShortcut {
    pub const CMD: u64 = 0x0010_0000;
    pub const CTRL: u64 = 0x0004_0000;
    pub const OPT: u64 = 0x0008_0000;
    pub const SHIFT: u64 = 0x0002_0000;

    pub const EMERGENCY_PAUSE: Self = Self {
        key_code: 15,
        modifier_flags: 0x001C_0000, // Ctrl + Opt + Cmd + R
    };

    pub fn display_name(&self) -> String {
        let mut s = String::new();
        if self.modifier_flags & Self::CTRL != 0 {
            s.push('⌃');
        }
        if self.modifier_flags & Self::OPT != 0 {
            s.push('⌥');
        }
        if self.modifier_flags & Self::SHIFT != 0 {
            s.push('⇧');
        }
        if self.modifier_flags & Self::CMD != 0 {
            s.push('⌘');
        }
        s.push_str(key_code_name(self.key_code));
        s
    }
}

pub fn key_code_name(key_code: u16) -> &'static str {
    match key_code {
        0 => "A",
        1 => "S",
        2 => "D",
        3 => "F",
        4 => "H",
        5 => "G",
        6 => "Z",
        7 => "X",
        8 => "C",
        9 => "V",
        11 => "B",
        12 => "Q",
        13 => "W",
        14 => "E",
        15 => "R",
        16 => "Y",
        17 => "T",
        18 => "1",
        19 => "2",
        20 => "3",
        21 => "4",
        22 => "6",
        23 => "5",
        24 => "=",
        25 => "9",
        26 => "7",
        27 => "-",
        28 => "8",
        29 => "0",
        30 => "]",
        31 => "O",
        32 => "U",
        33 => "[",
        34 => "I",
        35 => "P",
        36 => "Return",
        37 => "L",
        38 => "J",
        39 => "'",
        40 => "K",
        41 => ";",
        42 => "\\",
        43 => ",",
        44 => "/",
        45 => "N",
        46 => "M",
        47 => ".",
        48 => "Tab",
        49 => "Space",
        50 => "`",
        51 => "Delete",
        53 => "Escape",
        115 => "Home",
        116 => "Page Up",
        119 => "End",
        121 => "Page Down",
        122 => "F1",
        120 => "F2",
        99 => "F3",
        118 => "F4",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        100 => "F8",
        101 => "F9",
        109 => "F10",
        103 => "F11",
        111 => "F12",
        123 => "←",
        124 => "→",
        125 => "↓",
        126 => "↑",
        _ => "Key",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum ButtonAction {
    Passthrough,
    Disabled,
    MouseButton(MouseButtonTarget),
    KeyboardShortcut(KeyboardShortcut),
    NextDpiStage,
    PreviousDpiStage,
    NextProfile,
    PreviousProfile,
    OpenApp(String),
    OpenUrl(String),
}

impl ButtonAction {
    pub fn display_name(&self) -> String {
        match self {
            Self::Passthrough => "Default (Passthrough)".into(),
            Self::Disabled => "Disabled".into(),
            Self::MouseButton(t) => format!("Mouse: {}", t.display_name()),
            Self::KeyboardShortcut(s) => format!("Shortcut: {}", s.display_name()),
            Self::NextDpiStage => "Next DPI Stage".into(),
            Self::PreviousDpiStage => "Previous DPI Stage".into(),
            Self::NextProfile => "Next Profile".into(),
            Self::PreviousProfile => "Previous Profile".into(),
            Self::OpenApp(p) => {
                let name = p.rsplit('/').next().unwrap_or(p);
                format!("Open App: {name}")
            }
            Self::OpenUrl(u) => format!("Open URL: {u}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutPreset {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub shortcut: KeyboardShortcut,
}

impl ShortcutPreset {
    pub const MACOS_PRESETS: &'static [ShortcutPreset] = &[
        ShortcutPreset {
            id: "back",
            title: "Back",
            category: "Browser & Finder",
            shortcut: KeyboardShortcut {
                key_code: 33,
                modifier_flags: KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "forward",
            title: "Forward",
            category: "Browser & Finder",
            shortcut: KeyboardShortcut {
                key_code: 30,
                modifier_flags: KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "copy",
            title: "Copy",
            category: "Editing",
            shortcut: KeyboardShortcut {
                key_code: 8,
                modifier_flags: KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "paste",
            title: "Paste",
            category: "Editing",
            shortcut: KeyboardShortcut {
                key_code: 9,
                modifier_flags: KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "undo",
            title: "Undo",
            category: "Editing",
            shortcut: KeyboardShortcut {
                key_code: 6,
                modifier_flags: KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "redo",
            title: "Redo",
            category: "Editing",
            shortcut: KeyboardShortcut {
                key_code: 6,
                modifier_flags: KeyboardShortcut::SHIFT | KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "missionControl",
            title: "Mission Control",
            category: "Window & Spaces",
            shortcut: KeyboardShortcut {
                key_code: 126,
                modifier_flags: KeyboardShortcut::CTRL,
            },
        },
        ShortcutPreset {
            id: "appExpose",
            title: "App Exposé",
            category: "Window & Spaces",
            shortcut: KeyboardShortcut {
                key_code: 125,
                modifier_flags: KeyboardShortcut::CTRL,
            },
        },
        ShortcutPreset {
            id: "spaceLeft",
            title: "Space Left",
            category: "Window & Spaces",
            shortcut: KeyboardShortcut {
                key_code: 123,
                modifier_flags: KeyboardShortcut::CTRL,
            },
        },
        ShortcutPreset {
            id: "spaceRight",
            title: "Space Right",
            category: "Window & Spaces",
            shortcut: KeyboardShortcut {
                key_code: 124,
                modifier_flags: KeyboardShortcut::CTRL,
            },
        },
        ShortcutPreset {
            id: "spotlight",
            title: "Spotlight",
            category: "System",
            shortcut: KeyboardShortcut {
                key_code: 49,
                modifier_flags: KeyboardShortcut::CMD,
            },
        },
        ShortcutPreset {
            id: "screenshot",
            title: "Screenshot",
            category: "System",
            shortcut: KeyboardShortcut {
                key_code: 21,
                modifier_flags: KeyboardShortcut::SHIFT | KeyboardShortcut::CMD,
            },
        },
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProfileAccentColor {
    Emerald,
    Blue,
    Indigo,
    Purple,
    Pink,
    Orange,
    Amber,
    Teal,
    Graphite,
}

impl ProfileAccentColor {
    pub const ALL: [Self; 9] = [
        Self::Emerald,
        Self::Blue,
        Self::Indigo,
        Self::Purple,
        Self::Pink,
        Self::Orange,
        Self::Amber,
        Self::Teal,
        Self::Graphite,
    ];

    pub const fn hex(self) -> u32 {
        match self {
            Self::Emerald => 0x44D62C,
            Self::Blue => 0x3B82F6,
            Self::Indigo => 0x6366F1,
            Self::Purple => 0xA855F7,
            Self::Pink => 0xEC4899,
            Self::Orange => 0xF97316,
            Self::Amber => 0xF59E0B,
            Self::Teal => 0x14B8A6,
            Self::Graphite => 0x64748B,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Emerald => "Razer Emerald",
            Self::Blue => "Blue",
            Self::Indigo => "Indigo",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
            Self::Orange => "Orange",
            Self::Amber => "Amber",
            Self::Teal => "Teal",
            Self::Graphite => "Graphite",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScrollDirection {
    Normal,
    Inverted,
}

impl ScrollDirection {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Inverted => "Inverted",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[repr(u8)]
pub enum ScrollWheelMode {
    Tactile = 0,
    FreeSpin = 1,
}

impl ScrollWheelMode {
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Tactile),
            1 => Some(Self::FreeSpin),
            _ => None,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Tactile => "Tactile",
            Self::FreeSpin => "Free Spin",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareWheelSettings {
    pub scroll_mode: Option<ScrollWheelMode>,
    pub acceleration_enabled: Option<bool>,
    pub smart_reel_enabled: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HorizontalScrollModifier {
    None,
    Shift,
}

impl HorizontalScrollModifier {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Shift => "Hold Shift",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareWheelSettings {
    #[serde(default = "default_scroll_direction")]
    pub scroll_direction: ScrollDirection,
    #[serde(default = "default_speed_multiplier")]
    pub vertical_speed_multiplier: f64,
    #[serde(default = "default_horizontal_modifier")]
    pub horizontal_scroll_modifier: HorizontalScrollModifier,
    pub wheel_up_action: Option<ButtonAction>,
    pub wheel_down_action: Option<ButtonAction>,
}

fn default_scroll_direction() -> ScrollDirection {
    ScrollDirection::Normal
}

const fn default_speed_multiplier() -> f64 {
    SoftwareWheelSettings::DEFAULT_SPEED_MULTIPLIER
}

fn default_horizontal_modifier() -> HorizontalScrollModifier {
    HorizontalScrollModifier::Shift
}

impl SoftwareWheelSettings {
    pub const MIN_SPEED_MULTIPLIER: f64 = 0.25;
    pub const MAX_SPEED_MULTIPLIER: f64 = 3.0;
    pub const DEFAULT_SPEED_MULTIPLIER: f64 = 1.0;

    pub fn sanitized_speed_multiplier(raw: f64) -> f64 {
        if !raw.is_finite() {
            return Self::DEFAULT_SPEED_MULTIPLIER;
        }
        raw.clamp(Self::MIN_SPEED_MULTIPLIER, Self::MAX_SPEED_MULTIPLIER)
    }
}

impl Default for SoftwareWheelSettings {
    fn default() -> Self {
        Self {
            scroll_direction: ScrollDirection::Normal,
            vertical_speed_multiplier: Self::DEFAULT_SPEED_MULTIPLIER,
            horizontal_scroll_modifier: HorizontalScrollModifier::Shift,
            wheel_up_action: None,
            wheel_down_action: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelSettings {
    #[serde(default)]
    pub hardware: HardwareWheelSettings,
    #[serde(default)]
    pub software: SoftwareWheelSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityResult {
    Supported,
    NotSupported,
    Unknown,
}

impl CapabilityResult {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Supported => "Supported",
            Self::NotSupported => "Not supported on this device",
            Self::Unknown => "Unknown (probe error)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WheelHardwareCapability {
    pub scroll_mode: CapabilityResult,
    pub acceleration: CapabilityResult,
    pub smart_reel: CapabilityResult,
}

impl Default for WheelHardwareCapability {
    fn default() -> Self {
        Self {
            scroll_mode: CapabilityResult::Unknown,
            acceleration: CapabilityResult::Unknown,
            smart_reel: CapabilityResult::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MouseProfile {
    pub id: Uuid,
    pub name: String,
    pub dpi_stages: Vec<u16>,
    #[serde(default)]
    pub dpi_stages_y: Option<Vec<u16>>,
    pub active_stage: usize,
    pub polling_rate_hz: u16,
    #[serde(default = "default_true")]
    pub auto_reapply_enabled: bool,
    #[serde(default = "PhysicalControl::default_mappings")]
    pub button_mappings: BTreeMap<PhysicalControl, ButtonAction>,
    #[serde(default)]
    pub wheel_settings: WheelSettings,
    #[serde(default)]
    pub remapper_enabled: bool,
    #[serde(default)]
    pub associated_app_bundle_ids: Vec<String>,
    #[serde(default)]
    pub icon_name: Option<String>,
    #[serde(default)]
    pub accent_color_name: Option<String>,
}

const fn default_true() -> bool {
    true
}

impl MouseProfile {
    pub fn new(name: impl Into<String>, dpi_stages: Vec<u16>, active_stage: usize, polling_rate_hz: u16) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            dpi_stages,
            dpi_stages_y: None,
            active_stage,
            polling_rate_hz,
            auto_reapply_enabled: true,
            button_mappings: PhysicalControl::default_mappings(),
            wheel_settings: WheelSettings::default(),
            remapper_enabled: false,
            associated_app_bundle_ids: Vec::new(),
            icon_name: Some("mouse".into()),
            accent_color_name: Some("emerald".into()),
        }
    }

    pub fn active_dpi(&self) -> u16 {
        if self.dpi_stages.is_empty() {
            return crate::device::DeviceDescriptor::MIN_DPI;
        }
        let idx = self.active_stage.saturating_sub(1).min(self.dpi_stages.len() - 1);
        self.dpi_stages[idx]
    }

    pub fn resolved_dpi_stages_y(&self) -> Vec<u16> {
        if let Some(y) = &self.dpi_stages_y
            && y.len() == self.dpi_stages.len()
        {
            return y.clone();
        }
        self.dpi_stages.clone()
    }

    pub fn active_dpi_y(&self) -> u16 {
        let y = self.resolved_dpi_stages_y();
        if y.is_empty() {
            return crate::device::DeviceDescriptor::MIN_DPI;
        }
        let idx = self.active_stage.saturating_sub(1).min(y.len() - 1);
        y[idx]
    }

    pub fn has_independent_xy_dpi(&self) -> bool {
        self.dpi_stages_y.is_some() && self.resolved_dpi_stages_y() != self.dpi_stages
    }

    pub fn migrate_button2_alias(&mut self) {
        let wheel = self
            .button_mappings
            .get(&PhysicalControl::WheelClick)
            .cloned()
            .unwrap_or(ButtonAction::Passthrough);
        let middle = self
            .button_mappings
            .get(&PhysicalControl::MiddleClick)
            .cloned()
            .unwrap_or(ButtonAction::Passthrough);
        if wheel == ButtonAction::Passthrough && middle != ButtonAction::Passthrough {
            self.button_mappings.insert(PhysicalControl::WheelClick, middle);
        }
        self.button_mappings.remove(&PhysicalControl::MiddleClick);
    }

    pub fn resolved_accent(&self) -> ProfileAccentColor {
        match self.accent_color_name.as_deref() {
            Some("blue") => ProfileAccentColor::Blue,
            Some("indigo") => ProfileAccentColor::Indigo,
            Some("purple") => ProfileAccentColor::Purple,
            Some("pink") => ProfileAccentColor::Pink,
            Some("orange") => ProfileAccentColor::Orange,
            Some("amber") => ProfileAccentColor::Amber,
            Some("teal") => ProfileAccentColor::Teal,
            Some("graphite") => ProfileAccentColor::Graphite,
            _ => ProfileAccentColor::Emerald,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceState {
    pub is_connected: bool,
    pub battery_percent: Option<u8>,
    pub is_charging: bool,
    pub dpi_x: Option<u16>,
    pub dpi_y: Option<u16>,
    pub dpi_stages: Vec<u16>,
    pub dpi_stages_y: Vec<u16>,
    pub active_dpi_stage: Option<usize>,
    pub polling_rate_hz: Option<u16>,
}

impl Default for DeviceState {
    fn default() -> Self {
        Self {
            is_connected: false,
            battery_percent: None,
            is_charging: false,
            dpi_x: None,
            dpi_y: None,
            dpi_stages: Vec::new(),
            dpi_stages_y: Vec::new(),
            active_dpi_stage: None,
            polling_rate_hz: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MenuBarDisplayMode {
    IconAndBattery,
    IconBatteryAndDpi,
    IconAndProfile,
    IconOnly,
}

impl MenuBarDisplayMode {
    pub const ALL: [Self; 4] = [
        Self::IconAndBattery,
        Self::IconBatteryAndDpi,
        Self::IconAndProfile,
        Self::IconOnly,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::IconAndBattery => "Icon + Battery",
            Self::IconBatteryAndDpi => "Icon + Battery + DPI",
            Self::IconAndProfile => "Icon + Profile",
            Self::IconOnly => "Icon Only",
        }
    }

    pub fn format_label(
        self,
        is_connected: bool,
        battery: Option<u8>,
        is_charging: bool,
        active_dpi: u16,
        profile_name: &str,
    ) -> Option<String> {
        if !is_connected {
            return None;
        }
        let bat = battery.map(|p| if is_charging { format!("{p}%⚡") } else { format!("{p}%") });
        match self {
            Self::IconOnly => None,
            Self::IconAndBattery => bat,
            Self::IconBatteryAndDpi => {
                let mut parts = Vec::new();
                if let Some(b) = bat {
                    parts.push(b);
                }
                if active_dpi > 0 {
                    parts.push(format!("{active_dpi}"));
                }
                if parts.is_empty() { None } else { Some(parts.join(" • ")) }
            }
            Self::IconAndProfile => {
                let trimmed = profile_name.trim();
                let mut parts = Vec::new();
                if !trimmed.is_empty() && trimmed != "—" {
                    let trunc: String = trimmed.chars().take(14).collect();
                    if trimmed.chars().count() > 14 {
                        parts.push(format!("{trunc}…"));
                    } else {
                        parts.push(trunc);
                    }
                }
                if let Some(b) = bat {
                    parts.push(b);
                }
                if parts.is_empty() { None } else { Some(parts.join(" • ")) }
            }
        }
    }
}
