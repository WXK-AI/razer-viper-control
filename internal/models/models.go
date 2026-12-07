package models

import (
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"math"
)

const (
	VendorID            uint16 = 0x1532
	ProductID           uint16 = 0x00B8
	ProductName                = "Razer Viper V3 HyperSpeed"
	TransactionID       uint8  = 0x1F
	FeatureReportLength        = 90
	MinDPI              uint16 = 100
	MaxDPI              uint16 = 30000
	MaxDPIStages               = 5
)

var SupportedPollingRates = []uint16{125, 500, 1000}

type PhysicalControl string

const (
	ControlLeftClick   PhysicalControl = "leftClick"
	ControlRightClick  PhysicalControl = "rightClick"
	ControlWheelClick  PhysicalControl = "wheelClick"
	ControlSideButton1 PhysicalControl = "sideButton1"
	ControlSideButton2 PhysicalControl = "sideButton2"
	ControlDPIButton   PhysicalControl = "dpiButton"
	ControlMiddleClick PhysicalControl = "middleClick"
)

var AssignableControls = []PhysicalControl{
	ControlLeftClick,
	ControlRightClick,
	ControlWheelClick,
	ControlSideButton1,
	ControlSideButton2,
	ControlDPIButton,
}

func (c PhysicalControl) DisplayName() string {
	switch c {
	case ControlLeftClick:
		return "Left Click"
	case ControlRightClick:
		return "Right Click"
	case ControlWheelClick:
		return "Middle / Wheel Click"
	case ControlSideButton1:
		return "Side Button 4 (Back)"
	case ControlSideButton2:
		return "Side Button 5 (Forward)"
	case ControlDPIButton:
		return "DPI Cycle Button"
	case ControlMiddleClick:
		return "Middle Click"
	default:
		return string(c)
	}
}

type MouseButtonTarget string

const (
	TargetLeft   MouseButtonTarget = "left"
	TargetRight  MouseButtonTarget = "right"
	TargetMiddle MouseButtonTarget = "middle"
	TargetBack   MouseButtonTarget = "back"
	TargetFwd    MouseButtonTarget = "forward"
)

type KeyboardShortcut struct {
	KeyCode       uint16 `json:"keyCode"`
	ModifierFlags uint64 `json:"modifierFlags"`
}

var EmergencyPauseShortcut = KeyboardShortcut{
	KeyCode:       15,
	ModifierFlags: 0x001C_0000, // Ctrl + Option + Command + R
}

func (k KeyboardShortcut) DisplayName() string {
	mods := ""
	if k.ModifierFlags&0x0004_0000 != 0 {
		mods += "⌃"
	}
	if k.ModifierFlags&0x0008_0000 != 0 {
		mods += "⌥"
	}
	if k.ModifierFlags&0x0002_0000 != 0 {
		mods += "⇧"
	}
	if k.ModifierFlags&0x0010_0000 != 0 {
		mods += "⌘"
	}
	return mods + KeyCodeName(k.KeyCode)
}

func KeyCodeName(code uint16) string {
	switch code {
	case 0:
		return "A"
	case 8:
		return "C"
	case 9:
		return "V"
	case 15:
		return "R"
	case 17:
		return "T"
	case 30:
		return "]"
	case 33:
		return "["
	case 36:
		return "Return"
	case 48:
		return "Tab"
	case 49:
		return "Space"
	case 53:
		return "Esc"
	case 123:
		return "←"
	case 124:
		return "→"
	case 125:
		return "↓"
	case 126:
		return "↑"
	default:
		return fmt.Sprintf("Key(%d)", code)
	}
}

type ButtonAction struct {
	Type        string            `json:"type"`
	MouseButton MouseButtonTarget `json:"mouseButton,omitempty"`
	Shortcut    *KeyboardShortcut `json:"shortcut,omitempty"`
	URL         string            `json:"url,omitempty"`
	AppPath     string            `json:"appPath,omitempty"`
}

func (a ButtonAction) DisplayName() string {
	switch a.Type {
	case "passthrough", "":
		return "Default"
	case "disabled":
		return "Disabled"
	case "leftClick":
		return "Left Click"
	case "rightClick":
		return "Right Click"
	case "middleClick":
		return "Middle Click"
	case "nextDPIStage":
		return "Next DPI Stage"
	case "previousDPIStage":
		return "Previous DPI Stage"
	case "nextProfile":
		return "Next Profile"
	case "mouseButton":
		return "Mouse: " + string(a.MouseButton)
	case "keyboardShortcut":
		if a.Shortcut != nil {
			return "Shortcut: " + a.Shortcut.DisplayName()
		}
		return "Shortcut"
	case "openURL":
		return "Open URL: " + a.URL
	case "openApp":
		return "Open App: " + a.AppPath
	default:
		return a.Type
	}
}

type ShortcutPreset struct {
	ID       string           `json:"id"`
	Title    string           `json:"title"`
	Category string           `json:"category"`
	Shortcut KeyboardShortcut `json:"shortcut"`
}

var MacOSShortcutPresets = []ShortcutPreset{
	{ID: "back", Title: "Back", Category: "Navigation", Shortcut: KeyboardShortcut{KeyCode: 33, ModifierFlags: 0x0010_0000}},
	{ID: "forward", Title: "Forward", Category: "Navigation", Shortcut: KeyboardShortcut{KeyCode: 30, ModifierFlags: 0x0010_0000}},
	{ID: "mission_control", Title: "Mission Control", Category: "Window", Shortcut: KeyboardShortcut{KeyCode: 126, ModifierFlags: 0x0004_0000}},
	{ID: "space_left", Title: "Prev Space", Category: "Window", Shortcut: KeyboardShortcut{KeyCode: 123, ModifierFlags: 0x0004_0000}},
	{ID: "space_right", Title: "Next Space", Category: "Window", Shortcut: KeyboardShortcut{KeyCode: 124, ModifierFlags: 0x0004_0000}},
	{ID: "copy", Title: "Copy", Category: "Editing", Shortcut: KeyboardShortcut{KeyCode: 8, ModifierFlags: 0x0010_0000}},
	{ID: "paste", Title: "Paste", Category: "Editing", Shortcut: KeyboardShortcut{KeyCode: 9, ModifierFlags: 0x0010_0000}},
}

type ScrollWheelMode uint8

const (
	ScrollModeTactile  ScrollWheelMode = 0x00
	ScrollModeFreeSpin ScrollWheelMode = 0x01
)

type ScrollDirection string

const (
	ScrollDirectionNormal   ScrollDirection = "normal"
	ScrollDirectionInverted ScrollDirection = "inverted"
)

type HorizontalScrollModifier string

const (
	HorizontalModNone  HorizontalScrollModifier = "none"
	HorizontalModShift HorizontalScrollModifier = "shift"
)

type HardwareWheelSettings struct {
	ScrollMode          *uint8 `json:"scrollMode,omitempty"`
	AccelerationEnabled *bool  `json:"accelerationEnabled,omitempty"`
	SmartReelEnabled    *bool  `json:"smartReelEnabled,omitempty"`
}

type SoftwareWheelSettings struct {
	ScrollDirection          ScrollDirection          `json:"scrollDirection"`
	VerticalSpeedMultiplier  float64                  `json:"verticalSpeedMultiplier"`
	HorizontalScrollModifier HorizontalScrollModifier `json:"horizontalScrollModifier"`
	WheelUpAction            *ButtonAction            `json:"wheelUpAction,omitempty"`
	WheelDownAction          *ButtonAction            `json:"wheelDownAction,omitempty"`
}

func DefaultSoftwareWheelSettings() SoftwareWheelSettings {
	return SoftwareWheelSettings{
		ScrollDirection:          ScrollDirectionNormal,
		VerticalSpeedMultiplier:  1.0,
		HorizontalScrollModifier: HorizontalModShift,
	}
}

func SanitizeSpeedMultiplier(raw float64) float64 {
	if math.IsNaN(raw) || math.IsInf(raw, 0) {
		return 1.0
	}
	if raw < 0.25 {
		return 0.25
	}
	if raw > 3.0 {
		return 3.0
	}
	return raw
}

type WheelSettings struct {
	Hardware HardwareWheelSettings `json:"hardware"`
	Software SoftwareWheelSettings `json:"software"`
}

type CapabilityResult string

const (
	CapabilitySupported    CapabilityResult = "supported"
	CapabilityNotSupported CapabilityResult = "notSupported"
	CapabilityUnknown      CapabilityResult = "unknown"
)

type WheelHardwareCapability struct {
	ScrollMode   CapabilityResult `json:"scrollMode"`
	Acceleration CapabilityResult `json:"acceleration"`
	SmartReel    CapabilityResult `json:"smartReel"`
}

type MouseProfile struct {
	ID                     string                     `json:"id"`
	Name                   string                     `json:"name"`
	DPIStages              []uint16                   `json:"dpiStages"`
	DPIStagesY             []uint16                   `json:"dpiStagesY,omitempty"`
	ActiveStage            int                        `json:"activeStage"`
	PollingRateHz          uint16                     `json:"pollingRateHz"`
	AutoReapplyEnabled     bool                       `json:"autoReapplyEnabled"`
	ButtonMappings         map[PhysicalControl]ButtonAction `json:"buttonMappings"`
	WheelSettings          WheelSettings              `json:"wheelSettings"`
	RemapperEnabled        bool                       `json:"remapperEnabled"`
	AssociatedAppBundleIDs []string                   `json:"associatedAppBundleIds,omitempty"`
	IconName               string                     `json:"iconName,omitempty"`
	AccentColorName        string                     `json:"accentColorName,omitempty"`
}

func NewUUIDv4() string {
	var b [16]byte
	_, _ = rand.Read(b[:])
	b[6] = (b[6] & 0x0f) | 0x40
	b[8] = (b[8] & 0x3f) | 0x80
	h := hex.EncodeToString(b[:])
	return fmt.Sprintf("%s-%s-%s-%s-%s", h[0:8], h[8:12], h[12:16], h[16:20], h[20:32])
}

func DefaultButtonMappings() map[PhysicalControl]ButtonAction {
	return map[PhysicalControl]ButtonAction{
		ControlLeftClick:   {Type: "passthrough"},
		ControlRightClick:  {Type: "passthrough"},
		ControlWheelClick:  {Type: "passthrough"},
		ControlSideButton1: {Type: "passthrough"},
		ControlSideButton2: {Type: "passthrough"},
		ControlDPIButton:   {Type: "passthrough"},
	}
}

func NewMouseProfile(name string, stages []uint16, activeStage int, hz uint16) MouseProfile {
	cp := make([]uint16, len(stages))
	copy(cp, stages)
	return MouseProfile{
		ID:                 NewUUIDv4(),
		Name:               name,
		DPIStages:          cp,
		ActiveStage:        activeStage,
		PollingRateHz:      hz,
		AutoReapplyEnabled: true,
		ButtonMappings:     DefaultButtonMappings(),
		WheelSettings:      WheelSettings{Software: DefaultSoftwareWheelSettings()},
	}
}

func (p *MouseProfile) ActiveDPI() uint16 {
	if len(p.DPIStages) == 0 {
		return MinDPI
	}
	idx := p.ActiveStage - 1
	if idx < 0 {
		idx = 0
	}
	if idx >= len(p.DPIStages) {
		idx = len(p.DPIStages) - 1
	}
	return p.DPIStages[idx]
}

func (p *MouseProfile) ResolvedDPIStagesY() []uint16 {
	if len(p.DPIStagesY) == len(p.DPIStages) && len(p.DPIStagesY) > 0 {
		cp := make([]uint16, len(p.DPIStagesY))
		copy(cp, p.DPIStagesY)
		return cp
	}
	cp := make([]uint16, len(p.DPIStages))
	copy(cp, p.DPIStages)
	return cp
}

func (p *MouseProfile) ActiveDPIY() uint16 {
	ys := p.ResolvedDPIStagesY()
	if len(ys) == 0 {
		return MinDPI
	}
	idx := p.ActiveStage - 1
	if idx < 0 {
		idx = 0
	}
	if idx >= len(ys) {
		idx = len(ys) - 1
	}
	return ys[idx]
}

func (p *MouseProfile) HasIndependentXYDPI() bool {
	if len(p.DPIStagesY) != len(p.DPIStages) {
		return false
	}
	for i := range p.DPIStages {
		if p.DPIStages[i] != p.DPIStagesY[i] {
			return true
		}
	}
	return false
}

func (p *MouseProfile) Clone() MouseProfile {
	raw, _ := json.Marshal(p)
	var out MouseProfile
	_ = json.Unmarshal(raw, &out)
	return out
}

type ProfileBundle struct {
	SchemaVersion     int            `json:"schemaVersion"`
	SelectedProfileID string         `json:"selectedProfileId,omitempty"`
	Profiles          []MouseProfile `json:"profiles"`
}

func (b *ProfileBundle) SelectedProfile() *MouseProfile {
	if len(b.Profiles) == 0 {
		return nil
	}
	for i := range b.Profiles {
		if b.Profiles[i].ID == b.SelectedProfileID {
			return &b.Profiles[i]
		}
	}
	return &b.Profiles[0]
}

type DeviceState struct {
	IsConnected     bool     `json:"isConnected"`
	ProductName     string   `json:"productName"`
	TransportName   string   `json:"transportName"`
	BatteryPercent  *uint8   `json:"batteryPercent,omitempty"`
	IsCharging      bool     `json:"isCharging"`
	DPIX            *uint16  `json:"dpiX,omitempty"`
	DPIY            *uint16  `json:"dpiY,omitempty"`
	ActiveDPIStage  *int     `json:"activeDpiStage,omitempty"`
	DPIStages       []uint16 `json:"dpiStages"`
	DPIStagesY      []uint16 `json:"dpiStagesY"`
	PollingRateHz   *uint16  `json:"pollingRateHz,omitempty"`
}

type MenuBarDisplayMode string

const (
	MenuBarIconOnly          MenuBarDisplayMode = "iconOnly"
	MenuBarIconAndBattery    MenuBarDisplayMode = "iconAndBattery"
	MenuBarIconBatteryAndDPI MenuBarDisplayMode = "iconBatteryAndDpi"
	MenuBarIconAndProfile    MenuBarDisplayMode = "iconAndProfile"
)

func (m MenuBarDisplayMode) FormatLabel(connected bool, battery *uint8, charging bool, dpi uint16, profileName string) string {
	if !connected {
		return ""
	}
	bat := "--"
	if battery != nil {
		if charging {
			bat = fmt.Sprintf("%d%%⚡", *battery)
		} else {
			bat = fmt.Sprintf("%d%%", *battery)
		}
	}
	switch m {
	case MenuBarIconOnly:
		return ""
	case MenuBarIconAndBattery:
		return bat
	case MenuBarIconBatteryAndDPI:
		return fmt.Sprintf("%s • %d", bat, dpi)
	case MenuBarIconAndProfile:
		r := []rune(profileName)
		short := profileName
		if len(r) > 14 {
			short = string(r[:14]) + "…"
		}
		return fmt.Sprintf("%s • %s", short, bat)
	default:
		return bat
	}
}

type ProfilePreset struct {
	ID            string   `json:"id"`
	Name          string   `json:"name"`
	DPIStages     []uint16 `json:"dpiStages"`
	ActiveStage   int      `json:"activeStage"`
	PollingRateHz uint16   `json:"pollingRateHz"`
	IconName      string   `json:"iconName"`
	AccentColor   string   `json:"accentColorName"`
}

var BuiltinPresets = []ProfilePreset{
	{ID: "fps_esports", Name: "Esports FPS", DPIStages: []uint16{400, 800, 1600}, ActiveStage: 2, PollingRateHz: 1000, IconName: "scope", AccentColor: "red"},
	{ID: "macos_desktop", Name: "macOS Productivity", DPIStages: []uint16{800, 1600, 2400}, ActiveStage: 2, PollingRateHz: 500, IconName: "laptopcomputer", AccentColor: "razerGreen"},
	{ID: "creative_cad", Name: "Creative & CAD", DPIStages: []uint16{600, 1200, 2000, 3200}, ActiveStage: 2, PollingRateHz: 500, IconName: "paintbrush", AccentColor: "blue"},
	{ID: "low_power", Name: "Battery Saver", DPIStages: []uint16{800, 1600}, ActiveStage: 1, PollingRateHz: 125, IconName: "battery.75percent", AccentColor: "orange"},
}
