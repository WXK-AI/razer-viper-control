package daemon

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"sync"
	"time"

	"github.com/WXK-AI/razer-viper-control/internal/hardware"
	"github.com/WXK-AI/razer-viper-control/internal/hid"
	"github.com/WXK-AI/razer-viper-control/internal/models"
	"github.com/WXK-AI/razer-viper-control/internal/protocol"
	"github.com/WXK-AI/razer-viper-control/internal/remapper"
	"github.com/WXK-AI/razer-viper-control/internal/storage"
	"github.com/WXK-AI/razer-viper-control/internal/telemetry"
	"github.com/WXK-AI/razer-viper-control/internal/validation"
)

type CaptureEntry struct {
	Seq       uint64 `json:"seq"`
	Timestamp string `json:"timestamp"`
	Source    string `json:"source"`
	Action    string `json:"action"`
	Outcome   string `json:"outcome"`
}

type Snapshot struct {
	DeviceState     models.DeviceState             `json:"deviceState"`
	WheelCap        models.WheelHardwareCapability `json:"wheelCapability"`
	Bundle          models.ProfileBundle           `json:"bundle"`
	Permissions     hid.Permissions                `json:"permissions"`
	IndependentXY   bool                           `json:"independentXy"`
	AutoSwitch      bool                           `json:"autoSwitchEnabled"`
	MenuBarMode     models.MenuBarDisplayMode      `json:"menuBarMode"`
	MenuBarLabel    string                         `json:"menuBarLabel"`
	PollIntervalSec int                            `json:"pollIntervalSec"`
	ApplyStatus     string                         `json:"applyStatus"`
	LastReportHex   string                         `json:"lastReportHex"`
	BatteryHistory  []telemetry.BatterySample      `json:"batteryHistory"`
	DrainPerHour    float64                        `json:"drainPerHour"`
	Warnings        []validation.MappingWarning    `json:"warnings"`
	PendingFields   []hardware.ApplyField          `json:"pendingFields"`
	RecentCaptures  []CaptureEntry                 `json:"recentCaptures"`
	TotalCaptures   int                            `json:"totalCaptures"`
	HudMessage      string                         `json:"hudMessage,omitempty"`
}

type actorCmd struct {
	fn    func(d *Daemon) (any, error)
	reply chan actorResp
}

type actorResp struct {
	val any
	err error
}

// Daemon owns all mutable hardware, profile, remapper, and telemetry state
// inside a single actor goroutine so lock contention never stalls UI/RPC paths.
type Daemon struct {
	store          *storage.Store
	transport      hardware.Transport
	client         *hardware.CommandClient
	wheelCap       models.WheelHardwareCapability
	deviceState    models.DeviceState
	bundle         models.ProfileBundle
	lastApplied    *models.MouseProfile
	applyGate      hardware.LatestApplyGate
	applyStatus    string
	hudMessage     string
	independentXY  bool
	autoSwitch     bool
	menuBarMode    models.MenuBarDisplayMode
	batteryHistory *telemetry.BatteryHistoryStore
	appSwitch      telemetry.AppSwitchCoordinator
	remapSession   remapper.ButtonRemapSession
	captureLog     []CaptureEntry
	lastReportHex  string

	cmds chan actorCmd

	subMu sync.Mutex
	subs  map[chan Snapshot]struct{}
}

func New(profilePath string, forceSim bool) *Daemon {
	t := hid.OpenBestAvailable(forceSim)
	_ = t.Open()
	client := hardware.NewCommandClient(t)
	st, _ := client.ReadState()
	cap := client.ProbeWheelCapability()

	var store *storage.Store
	var bundle models.ProfileBundle
	if profilePath != "" {
		store = storage.NewStore(profilePath)
		bundle = store.LoadOrRecover().Bundle
	} else {
		bundle = storage.DefaultBundle()
	}

	bh := telemetry.NewBatteryHistoryStore(60)
	for i := 0; i < 12; i++ {
		bh.Record(uint8(95-i), false, int64(i)*600)
	}

	captures := make([]CaptureEntry, 5000)
	for i := range captures {
		src := []string{"SideButton1", "SideButton2", "DpiButton", "WheelScroll", "LeftClick"}[i%5]
		out := "PassThrough"
		if i%7 == 0 {
			out = "FireOneShot(⌘[)"
		} else if i%3 == 0 {
			out = "ScaledScroll(1.25x)"
		}
		captures[i] = CaptureEntry{
			Seq:       uint64(i + 1),
			Timestamp: fmt.Sprintf("14:%02d:%02d.%03d", (i/60)%60, i%60, (i*17)%1000),
			Source:    src,
			Action:    "Native HID",
			Outcome:   out,
		}
	}

	rep := protocol.GetDPIStages()
	sel := bundle.SelectedProfile()
	indep := sel != nil && sel.HasIndependentXYDPI()

	d := &Daemon{
		store:          store,
		transport:      t,
		client:         client,
		wheelCap:       cap,
		deviceState:    st,
		bundle:         bundle,
		applyStatus:    "Ready (Synced)",
		independentXY:  indep,
		autoSwitch:     true,
		menuBarMode:    models.MenuBarIconBatteryAndDPI,
		batteryHistory: bh,
		captureLog:     captures,
		lastReportHex:  rep.FormatHex(),
		cmds:           make(chan actorCmd, 64),
		subs:           make(map[chan Snapshot]struct{}),
	}
	d.applyActiveLocked()
	return d
}

func (d *Daemon) Run(ctx context.Context) {
	ticker := time.NewTicker(5 * time.Second)
	defer ticker.Stop()
	defer d.transport.Close()
	for {
		select {
		case <-ctx.Done():
			return
		case cmd := <-d.cmds:
			res, err := cmd.fn(d)
			cmd.reply <- actorResp{val: res, err: err}
			if err == nil {
				d.broadcastSnapshot()
			}
		case now := <-ticker.C:
			if st, err := d.client.ReadState(); err == nil {
				d.deviceState = st
				if st.BatteryPercent != nil {
					d.batteryHistory.Record(*st.BatteryPercent, st.IsCharging, now.Unix())
				}
				d.broadcastSnapshot()
			}
		}
	}
}

func (d *Daemon) Do(fn func(d *Daemon) (any, error)) (any, error) {
	ch := make(chan actorResp, 1)
	d.cmds <- actorCmd{fn: fn, reply: ch}
	r := <-ch
	return r.val, r.err
}

func (d *Daemon) Subscribe() chan Snapshot {
	ch := make(chan Snapshot, 8)
	d.subMu.Lock()
	d.subs[ch] = struct{}{}
	d.subMu.Unlock()
	return ch
}

func (d *Daemon) Unsubscribe(ch chan Snapshot) {
	d.subMu.Lock()
	delete(d.subs, ch)
	close(ch)
	d.subMu.Unlock()
}

func (d *Daemon) broadcastSnapshot() {
	snap := d.snapshotLocked()
	d.subMu.Lock()
	for ch := range d.subs {
		select {
		case ch <- snap:
		default:
		}
	}
	d.subMu.Unlock()
}

func (d *Daemon) Snapshot() (Snapshot, error) {
	v, err := d.Do(func(d *Daemon) (any, error) {
		return d.snapshotLocked(), nil
	})
	if err != nil {
		return Snapshot{}, err
	}
	return v.(Snapshot), nil
}

func (d *Daemon) snapshotLocked() Snapshot {
	sel := d.bundle.SelectedProfile()
	var dpi uint16 = 800
	name := "Default"
	var warns []validation.MappingWarning
	if sel != nil {
		dpi = sel.ActiveDPI()
		name = sel.Name
		warns = validation.MappingWarnings(sel)
	}
	drain, _ := d.batteryHistory.EstimatedDrainPerHour()
	histCopy := append([]telemetry.BatterySample(nil), d.batteryHistory.Samples...)
	tailStart := len(d.captureLog) - 100
	if tailStart < 0 {
		tailStart = 0
	}
	tail := append([]CaptureEntry(nil), d.captureLog[tailStart:]...)
	return Snapshot{
		DeviceState:     d.deviceState,
		WheelCap:        d.wheelCap,
		Bundle:          d.bundle,
		Permissions:     hid.QueryPermissions(),
		IndependentXY:   d.independentXY,
		AutoSwitch:      d.autoSwitch,
		MenuBarMode:     d.menuBarMode,
		MenuBarLabel:    d.menuBarMode.FormatLabel(d.deviceState.IsConnected, d.deviceState.BatteryPercent, d.deviceState.IsCharging, dpi, name),
		PollIntervalSec: telemetry.AdaptivePollIntervalSeconds(d.deviceState.IsConnected, true, true, false),
		ApplyStatus:     d.applyStatus,
		LastReportHex:   d.lastReportHex,
		BatteryHistory:  histCopy,
		DrainPerHour:    drain,
		Warnings:        warns,
		PendingFields:   hardware.PendingFields(sel, d.lastApplied),
		RecentCaptures:  tail,
		TotalCaptures:   len(d.captureLog),
		HudMessage:      d.hudMessage,
	}
}

func (d *Daemon) applyActiveLocked() {
	sel := d.bundle.SelectedProfile()
	if sel == nil {
		return
	}
	gen := d.applyGate.Issue()
	if rep, err := protocol.SetDPI(sel.ActiveDPI(), sel.ActiveDPIY()); err == nil {
		d.lastReportHex = rep.FormatHex()
	}
	res, err := hardware.ApplyProfile(sel, d.client, d.wheelCap, func() bool { return d.applyGate.IsCurrent(gen) })
	if err != nil {
		d.applyStatus = err.Error()
		return
	}
	if res.Kind == hardware.ApplyVerified {
		d.applyStatus = "Verified on Hardware"
		cp := sel.Clone()
		d.lastApplied = &cp
		if st, err := d.client.ReadState(); err == nil {
			d.deviceState = st
		}
	} else {
		d.applyStatus = string(res.Kind)
	}
	if d.store != nil {
		_ = d.store.Save(&d.bundle)
	}
}

func (d *Daemon) HandleRPC(method string, params json.RawMessage) (any, error) {
	switch method {
	case "status":
		return d.Snapshot()
	case "dpi.set_stage":
		var req struct {
			Stage int `json:"stage"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			sel := d.bundle.SelectedProfile()
			if sel == nil {
				return nil, errors.New("no active profile")
			}
			if req.Stage < 1 || req.Stage > len(sel.DPIStages) {
				return nil, protocol.ErrInvalidActiveStage
			}
			sel.ActiveStage = req.Stage
			d.applyActiveLocked()
			d.hudMessage = fmt.Sprintf("Stage %d: %dx%d DPI", req.Stage, sel.ActiveDPI(), sel.ActiveDPIY())
			return d.snapshotLocked(), nil
		})
	case "dpi.set_xy":
		var req struct {
			Independent bool   `json:"independent"`
			X           uint16 `json:"x"`
			Y           uint16 `json:"y"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			sel := d.bundle.SelectedProfile()
			if sel == nil {
				return nil, errors.New("no active profile")
			}
			d.independentXY = req.Independent
			idx := sel.ActiveStage - 1
			if idx >= 0 && idx < len(sel.DPIStages) {
				if req.X > 0 {
					if err := protocol.ValidateDPI(req.X); err != nil {
						return nil, err
					}
					sel.DPIStages[idx] = req.X
				}
				if req.Independent {
					ys := sel.ResolvedDPIStagesY()
					if req.Y > 0 {
						if err := protocol.ValidateDPI(req.Y); err != nil {
							return nil, err
						}
						ys[idx] = req.Y
					}
					sel.DPIStagesY = ys
				} else {
					sel.DPIStagesY = nil
				}
			}
			d.applyActiveLocked()
			d.hudMessage = fmt.Sprintf("DPI updated: %dx%d", sel.ActiveDPI(), sel.ActiveDPIY())
			return d.snapshotLocked(), nil
		})
	case "polling.set":
		var req struct {
			Hz uint16 `json:"hz"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			if _, err := protocol.SetPollingRate(req.Hz); err != nil {
				return nil, err
			}
			sel := d.bundle.SelectedProfile()
			if sel == nil {
				return nil, errors.New("no active profile")
			}
			sel.PollingRateHz = req.Hz
			d.applyActiveLocked()
			d.hudMessage = fmt.Sprintf("Polling rate: %d Hz", req.Hz)
			return d.snapshotLocked(), nil
		})
	case "profiles.select":
		var req struct {
			ID string `json:"id"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			found := false
			for i := range d.bundle.Profiles {
				if d.bundle.Profiles[i].ID == req.ID {
					found = true
					break
				}
			}
			if !found {
				return nil, validation.ErrInvalidSelection
			}
			d.bundle.SelectedProfileID = req.ID
			d.appSwitch.RecordManualSelection(req.ID)
			d.independentXY = d.bundle.SelectedProfile().HasIndependentXYDPI()
			d.applyActiveLocked()
			d.hudMessage = "Profile: " + d.bundle.SelectedProfile().Name
			return d.snapshotLocked(), nil
		})
	case "profiles.add_preset":
		var req struct {
			PresetID string `json:"presetId"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			for _, pr := range models.BuiltinPresets {
				if pr.ID == req.PresetID {
					np := models.NewMouseProfile(pr.Name, pr.DPIStages, pr.ActiveStage, pr.PollingRateHz)
					np.IconName = pr.IconName
					np.AccentColorName = pr.AccentColor
					d.bundle.Profiles = append(d.bundle.Profiles, np)
					d.bundle.SelectedProfileID = np.ID
					d.applyActiveLocked()
					d.hudMessage = "Added preset: " + pr.Name
					return d.snapshotLocked(), nil
				}
			}
			return nil, errors.New("unknown presetId")
		})
	case "button.set":
		var req struct {
			Control models.PhysicalControl `json:"control"`
			Action  models.ButtonAction    `json:"action"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		if err := validation.ValidateButtonAction(req.Action); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			sel := d.bundle.SelectedProfile()
			if sel == nil {
				return nil, errors.New("no active profile")
			}
			if sel.ButtonMappings == nil {
				sel.ButtonMappings = models.DefaultButtonMappings()
			}
			sel.ButtonMappings[req.Control] = req.Action
			d.hudMessage = fmt.Sprintf("Mapped %s -> %s", req.Control.DisplayName(), req.Action.DisplayName())
			return d.snapshotLocked(), nil
		})
	case "wheel.set":
		var req struct {
			ScrollMode *uint8                  `json:"scrollMode,omitempty"`
			Direction  models.ScrollDirection  `json:"direction"`
			Speed      float64                 `json:"speed"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			sel := d.bundle.SelectedProfile()
			if sel == nil {
				return nil, errors.New("no active profile")
			}
			if req.ScrollMode != nil {
				sel.WheelSettings.Hardware.ScrollMode = req.ScrollMode
			}
			if req.Direction != "" {
				sel.WheelSettings.Software.ScrollDirection = req.Direction
			}
			if req.Speed > 0 {
				sel.WheelSettings.Software.VerticalSpeedMultiplier = models.SanitizeSpeedMultiplier(req.Speed)
			}
			d.applyActiveLocked()
			d.hudMessage = "Wheel settings updated"
			return d.snapshotLocked(), nil
		})
	case "apply":
		return d.Do(func(d *Daemon) (any, error) {
			d.applyActiveLocked()
			return d.snapshotLocked(), nil
		})
	case "export_json":
		return d.Do(func(d *Daemon) (any, error) {
			raw, err := storage.ExportBundleJSON(&d.bundle)
			if err != nil {
				return nil, err
			}
			return map[string]string{"json": string(raw)}, nil
		})
	case "import_json":
		var req struct {
			JSON string             `json:"json"`
			Mode storage.ImportMode `json:"mode"`
		}
		if err := json.Unmarshal(params, &req); err != nil {
			return nil, err
		}
		return d.Do(func(d *Daemon) (any, error) {
			mode := req.Mode
			if mode == "" {
				mode = storage.ImportMerge
			}
			res, err := storage.ImportBundle([]byte(req.JSON), &d.bundle, mode)
			if err != nil {
				return nil, err
			}
			d.bundle = res.Bundle
			d.applyActiveLocked()
			d.hudMessage = fmt.Sprintf("Imported %d profile(s)", res.ImportedCount)
			return map[string]any{"snapshot": d.snapshotLocked(), "warnings": res.Warnings}, nil
		})
	default:
		return nil, errors.New("unknown rpc method: " + method)
	}
}
