package hardware

import (
	"errors"
	"sync"
	"sync/atomic"
	"time"

	"github.com/WXK-AI/razer-viper-control/internal/models"
	"github.com/WXK-AI/razer-viper-control/internal/protocol"
)

var (
	ErrDeviceNotOpen     = errors.New("hid device is not open")
	ErrPermissionDenied  = errors.New("hid input monitoring permission denied")
	ErrDeviceBusy        = errors.New("mouse reported BUSY after max retries")
	ErrUnsupportedCmd    = errors.New("command not supported by device")
	ErrBlockedExclusive  = errors.New("feature report blocked by exclusive driver")
	ErrTimeout           = errors.New("hid command timed out")
	ErrInvalidResponse   = errors.New("unexpected hid report payload")
)

type Transport interface {
	Name() string
	Open() error
	Close()
	SetFeatureReport(report [protocol.ReportLength]byte) error
	GetFeatureReport() ([protocol.ReportLength]byte, error)
	Sleep(d time.Duration)
}

type MockCommandLog struct {
	Class uint8  `json:"class"`
	ID    uint8  `json:"id"`
	Hex   string `json:"hex"`
}

type MockViperDevice struct {
	mu                 sync.Mutex
	BatteryRaw         uint8
	Charging           bool
	DPIX               uint16
	DPIY               uint16
	ActiveStage        int
	Stages             []protocol.DPIStageXY
	PollingRateHz      uint16
	ScrollMode         uint8
	ScrollAcceleration bool
	SmartReel          bool
	BusyRemaining      int
	lastReply          protocol.RazerReport
	CommandLog         []MockCommandLog
}

func NewMockViperDevice() *MockViperDevice {
	return &MockViperDevice{
		BatteryRaw:         214, // ~84%
		DPIX:               1600,
		DPIY:               1600,
		ActiveStage:        2,
		Stages:             []protocol.DPIStageXY{{800, 800}, {1600, 1600}, {3200, 3200}},
		PollingRateHz:      1000,
		ScrollMode:         uint8(models.ScrollModeTactile),
		ScrollAcceleration: false,
		SmartReel:          false,
	}
}

func (m *MockViperDevice) Name() string { return "Simulator (Razer Viper V3 HS)" }
func (m *MockViperDevice) Open() error  { return nil }
func (m *MockViperDevice) Close()       {}
func (m *MockViperDevice) Sleep(time.Duration) {}

func (m *MockViperDevice) SetFeatureReport(raw [protocol.ReportLength]byte) error {
	req, err := protocol.FromBytes(raw[:])
	if err != nil {
		return err
	}
	m.mu.Lock()
	defer m.mu.Unlock()

	if len(m.CommandLog) > 512 {
		m.CommandLog = m.CommandLog[len(m.CommandLog)-256:]
	}
	m.CommandLog = append(m.CommandLog, MockCommandLog{
		Class: req.CommandClass,
		ID:    req.CommandID,
		Hex:   req.FormatHex(),
	})

	if m.BusyRemaining > 0 {
		m.BusyRemaining--
		rep := req
		rep.Status = protocol.StatusBusy
		rep.RefreshCRC()
		m.lastReply = rep
		return nil
	}

	rep := req
	rep.Status = protocol.StatusSuccessful
	switch {
	case req.CommandClass == 0x07 && req.CommandID == 0x80:
		rep.Arguments[1] = m.BatteryRaw
	case req.CommandClass == 0x07 && req.CommandID == 0x84:
		if m.Charging {
			rep.Arguments[1] = 1
		} else {
			rep.Arguments[1] = 0
		}
	case req.CommandClass == 0x00 && req.CommandID == 0x85:
		switch m.PollingRateHz {
		case 1000:
			rep.Arguments[0] = 0x01
		case 500:
			rep.Arguments[0] = 0x02
		default:
			rep.Arguments[0] = 0x08
		}
	case req.CommandClass == 0x00 && req.CommandID == 0x05:
		switch req.Arguments[0] {
		case 0x01:
			m.PollingRateHz = 1000
		case 0x02:
			m.PollingRateHz = 500
		case 0x08:
			m.PollingRateHz = 125
		}
	case req.CommandClass == 0x04 && req.CommandID == 0x85:
		rep.Arguments[1] = uint8(m.DPIX >> 8)
		rep.Arguments[2] = uint8(m.DPIX)
		rep.Arguments[3] = uint8(m.DPIY >> 8)
		rep.Arguments[4] = uint8(m.DPIY)
	case req.CommandClass == 0x04 && req.CommandID == 0x05:
		x, y := req.DecodeDPI()
		m.DPIX, m.DPIY = x, y
	case req.CommandClass == 0x04 && req.CommandID == 0x86:
		filled, _ := protocol.SetDPIStagesXY(m.ActiveStage, m.Stages)
		rep = filled
		rep.CommandID = 0x86
		rep.Status = protocol.StatusSuccessful
	case req.CommandClass == 0x04 && req.CommandID == 0x06:
		var tmp [models.MaxDPIStages]protocol.DPIStageXY
		active, cnt, err := req.DecodeDPIStagesInto(tmp[:])
		if err == nil {
			m.ActiveStage = active
			m.Stages = append([]protocol.DPIStageXY(nil), tmp[:cnt]...)
			if active >= 1 && active <= cnt {
				m.DPIX, m.DPIY = tmp[active-1].X, tmp[active-1].Y
			}
		}
	case req.CommandClass == 0x02 && req.CommandID == 0x94:
		rep.Arguments[1] = m.ScrollMode
	case req.CommandClass == 0x02 && req.CommandID == 0x14:
		m.ScrollMode = req.Arguments[1]
	case req.CommandClass == 0x02 && req.CommandID == 0x96:
		if m.ScrollAcceleration {
			rep.Arguments[1] = 1
		}
	case req.CommandClass == 0x02 && req.CommandID == 0x16:
		m.ScrollAcceleration = req.Arguments[1] != 0
	case req.CommandClass == 0x02 && req.CommandID == 0x97:
		if m.SmartReel {
			rep.Arguments[1] = 1
		}
	case req.CommandClass == 0x02 && req.CommandID == 0x17:
		m.SmartReel = req.Arguments[1] != 0
	default:
		rep.Status = protocol.StatusNotSupported
	}
	rep.RefreshCRC()
	m.lastReply = rep
	return nil
}

func (m *MockViperDevice) GetFeatureReport() ([protocol.ReportLength]byte, error) {
	m.mu.Lock()
	defer m.mu.Unlock()
	return m.lastReply.ToBytes(), nil
}

type CommandClient struct {
	transport Transport
}

func NewCommandClient(t Transport) *CommandClient {
	return &CommandClient{transport: t}
}

func (c *CommandClient) TransportName() string {
	return c.transport.Name()
}

func (c *CommandClient) Send(req protocol.RazerReport) (protocol.RazerReport, error) {
	const maxBusyAttempts = 6
	for attempt := 0; attempt < maxBusyAttempts; attempt++ {
		if err := c.transport.SetFeatureReport(req.ToBytes()); err != nil {
			return protocol.RazerReport{}, err
		}
		for poll := 0; poll < 5; poll++ {
			c.transport.Sleep(5 * time.Millisecond)
			raw, err := c.transport.GetFeatureReport()
			if err != nil {
				return protocol.RazerReport{}, err
			}
			rep, err := protocol.FromBytes(raw[:])
			if err != nil {
				return protocol.RazerReport{}, err
			}
			switch rep.Status {
			case protocol.StatusSuccessful:
				return rep, nil
			case protocol.StatusBusy:
				goto retryBusy
			case protocol.StatusNotSupported:
				return rep, ErrUnsupportedCmd
			case protocol.StatusTimeout:
				return protocol.RazerReport{}, ErrTimeout
			}
		}
	retryBusy:
		c.transport.Sleep(15 * time.Millisecond)
	}
	return protocol.RazerReport{}, ErrDeviceBusy
}

func (c *CommandClient) ReadState() (models.DeviceState, error) {
	st := models.DeviceState{
		IsConnected:   true,
		ProductName:   models.ProductName,
		TransportName: c.transport.Name(),
	}
	if batRep, err := c.Send(protocol.GetBatteryLevel()); err == nil {
		b := batRep.DecodeBatteryPercent()
		st.BatteryPercent = &b
	}
	if chgRep, err := c.Send(protocol.GetChargingStatus()); err == nil {
		st.IsCharging = chgRep.DecodeCharging()
	}
	if pollRep, err := c.Send(protocol.GetPollingRate()); err == nil {
		if hz, ok := pollRep.DecodePollingRateHz(); ok {
			st.PollingRateHz = &hz
		}
	}
	if dpiRep, err := c.Send(protocol.GetDPI()); err == nil {
		x, y := dpiRep.DecodeDPI()
		st.DPIX, st.DPIY = &x, &y
	}
	if stagesRep, err := c.Send(protocol.GetDPIStages()); err == nil {
		var buf [models.MaxDPIStages]protocol.DPIStageXY
		if active, cnt, err := stagesRep.DecodeDPIStagesInto(buf[:]); err == nil {
			st.ActiveDPIStage = &active
			st.DPIStages = make([]uint16, cnt)
			st.DPIStagesY = make([]uint16, cnt)
			for i := 0; i < cnt; i++ {
				st.DPIStages[i] = buf[i].X
				st.DPIStagesY[i] = buf[i].Y
			}
		}
	}
	return st, nil
}

func (c *CommandClient) ProbeWheelCapability() models.WheelHardwareCapability {
	probe := func(req protocol.RazerReport) models.CapabilityResult {
		_, err := c.Send(req)
		if err == nil {
			return models.CapabilitySupported
		}
		if errors.Is(err, ErrUnsupportedCmd) {
			return models.CapabilityNotSupported
		}
		return models.CapabilityUnknown
	}
	return models.WheelHardwareCapability{
		ScrollMode:   probe(protocol.GetScrollMode()),
		Acceleration: probe(protocol.GetScrollAcceleration()),
		SmartReel:    probe(protocol.GetScrollSmartReel()),
	}
}

func (c *CommandClient) ReadHardwareWheelSettings(cap models.WheelHardwareCapability) models.HardwareWheelSettings {
	var out models.HardwareWheelSettings
	if cap.ScrollMode == models.CapabilitySupported {
		if rep, err := c.Send(protocol.GetScrollMode()); err == nil {
			m := rep.Arguments[1]
			out.ScrollMode = &m
		}
	}
	if cap.Acceleration == models.CapabilitySupported {
		if rep, err := c.Send(protocol.GetScrollAcceleration()); err == nil {
			v := rep.Arguments[1] != 0
			out.AccelerationEnabled = &v
		}
	}
	if cap.SmartReel == models.CapabilitySupported {
		if rep, err := c.Send(protocol.GetScrollSmartReel()); err == nil {
			v := rep.Arguments[1] != 0
			out.SmartReelEnabled = &v
		}
	}
	return out
}

type ApplyField string

const (
	FieldPollingRate        ApplyField = "pollingRate"
	FieldDPIStages          ApplyField = "dpiStages"
	FieldDPI                ApplyField = "dpi"
	FieldScrollMode         ApplyField = "scrollMode"
	FieldScrollAcceleration ApplyField = "scrollAcceleration"
	FieldSmartReel          ApplyField = "smartReel"
)

type ApplyResultKind string

const (
	ApplyVerified   ApplyResultKind = "verified"
	ApplyUnverified ApplyResultKind = "unverified"
	ApplySuperseded ApplyResultKind = "superseded"
)

type ApplyResult struct {
	Kind       ApplyResultKind `json:"kind"`
	PlanCount  int             `json:"planCount"`
	Mismatches []ApplyField    `json:"mismatches,omitempty"`
}

type LatestApplyGate struct {
	gen atomic.Uint64
}

func (g *LatestApplyGate) Issue() uint64            { return g.gen.Add(1) }
func (g *LatestApplyGate) IsCurrent(gen uint64) bool { return g.gen.Load() == gen }

func BuildApplyPlan(cur models.DeviceState, target *models.MouseProfile, wheelCur models.HardwareWheelSettings, cap models.WheelHardwareCapability) []ApplyField {
	var fields []ApplyField
	if cur.PollingRateHz == nil || *cur.PollingRateHz != target.PollingRateHz {
		fields = append(fields, FieldPollingRate)
	}
	ysTarget := target.ResolvedDPIStagesY()
	stagesDiff := cur.ActiveDPIStage == nil || *cur.ActiveDPIStage != target.ActiveStage ||
		!equalU16Slice(cur.DPIStages, target.DPIStages) ||
		!equalU16Slice(cur.DPIStagesY, ysTarget)
	if stagesDiff {
		fields = append(fields, FieldDPIStages)
	}
	tx, ty := target.ActiveDPI(), target.ActiveDPIY()
	if cur.DPIX == nil || cur.DPIY == nil || *cur.DPIX != tx || *cur.DPIY != ty {
		fields = append(fields, FieldDPI)
	}
	if cap.ScrollMode == models.CapabilitySupported && target.WheelSettings.Hardware.ScrollMode != nil {
		if wheelCur.ScrollMode == nil || *wheelCur.ScrollMode != *target.WheelSettings.Hardware.ScrollMode {
			fields = append(fields, FieldScrollMode)
		}
	}
	if cap.Acceleration == models.CapabilitySupported && target.WheelSettings.Hardware.AccelerationEnabled != nil {
		if wheelCur.AccelerationEnabled == nil || *wheelCur.AccelerationEnabled != *target.WheelSettings.Hardware.AccelerationEnabled {
			fields = append(fields, FieldScrollAcceleration)
		}
	}
	if cap.SmartReel == models.CapabilitySupported && target.WheelSettings.Hardware.SmartReelEnabled != nil {
		if wheelCur.SmartReelEnabled == nil || *wheelCur.SmartReelEnabled != *target.WheelSettings.Hardware.SmartReelEnabled {
			fields = append(fields, FieldSmartReel)
		}
	}
	return fields
}

func equalU16Slice(a, b []uint16) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

func ApplyProfile(target *models.MouseProfile, client *CommandClient, cap models.WheelHardwareCapability, isCurrent func() bool) (ApplyResult, error) {
	if isCurrent != nil && !isCurrent() {
		return ApplyResult{Kind: ApplySuperseded}, nil
	}
	state, err := client.ReadState()
	if err != nil {
		return ApplyResult{}, err
	}
	wheelCur := client.ReadHardwareWheelSettings(cap)
	plan := BuildApplyPlan(state, target, wheelCur, cap)
	if len(plan) == 0 {
		return ApplyResult{Kind: ApplyVerified, PlanCount: 0}, nil
	}

	writeFields := func(fields []ApplyField) error {
		for _, f := range fields {
			if isCurrent != nil && !isCurrent() {
				return nil
			}
			switch f {
			case FieldPollingRate:
				rep, err := protocol.SetPollingRate(target.PollingRateHz)
				if err != nil {
					return err
				}
				if _, err := client.Send(rep); err != nil {
					return err
				}
			case FieldDPIStages:
				ys := target.ResolvedDPIStagesY()
				pairs := make([]protocol.DPIStageXY, len(target.DPIStages))
				for i := range target.DPIStages {
					pairs[i] = protocol.DPIStageXY{X: target.DPIStages[i], Y: ys[i]}
				}
				rep, err := protocol.SetDPIStagesXY(target.ActiveStage, pairs)
				if err != nil {
					return err
				}
				if _, err := client.Send(rep); err != nil {
					return err
				}
			case FieldDPI:
				rep, err := protocol.SetDPI(target.ActiveDPI(), target.ActiveDPIY())
				if err != nil {
					return err
				}
				if _, err := client.Send(rep); err != nil {
					return err
				}
			case FieldScrollMode:
				if target.WheelSettings.Hardware.ScrollMode != nil {
					_, _ = client.Send(protocol.SetScrollMode(*target.WheelSettings.Hardware.ScrollMode))
				}
			case FieldScrollAcceleration:
				if target.WheelSettings.Hardware.AccelerationEnabled != nil {
					_, _ = client.Send(protocol.SetScrollAcceleration(*target.WheelSettings.Hardware.AccelerationEnabled))
				}
			case FieldSmartReel:
				if target.WheelSettings.Hardware.SmartReelEnabled != nil {
					_, _ = client.Send(protocol.SetScrollSmartReel(*target.WheelSettings.Hardware.SmartReelEnabled))
				}
			}
		}
		return nil
	}

	if err := writeFields(plan); err != nil {
		return ApplyResult{}, err
	}
	if isCurrent != nil && !isCurrent() {
		return ApplyResult{Kind: ApplySuperseded}, nil
	}

	// Readback verification + 1x automatic retry on mismatch
	verifyState, err := client.ReadState()
	if err != nil {
		return ApplyResult{}, err
	}
	mismatches := BuildApplyPlan(verifyState, target, client.ReadHardwareWheelSettings(cap), cap)
	if len(mismatches) > 0 {
		if err := writeFields(mismatches); err != nil {
			return ApplyResult{}, err
		}
		verifyState, err = client.ReadState()
		if err != nil {
			return ApplyResult{}, err
		}
		mismatches = BuildApplyPlan(verifyState, target, client.ReadHardwareWheelSettings(cap), cap)
	}
	if len(mismatches) == 0 {
		return ApplyResult{Kind: ApplyVerified, PlanCount: len(plan)}, nil
	}
	return ApplyResult{Kind: ApplyUnverified, PlanCount: len(plan), Mismatches: mismatches}, nil
}

func PendingFields(target *models.MouseProfile, baseline *models.MouseProfile) []ApplyField {
	if target == nil || baseline == nil {
		return nil
	}
	var diff []ApplyField
	if target.PollingRateHz != baseline.PollingRateHz {
		diff = append(diff, FieldPollingRate)
	}
	if target.ActiveStage != baseline.ActiveStage ||
		!equalU16Slice(target.DPIStages, baseline.DPIStages) ||
		!equalU16Slice(target.ResolvedDPIStagesY(), baseline.ResolvedDPIStagesY()) {
		diff = append(diff, FieldDPIStages, FieldDPI)
	}
	return diff
}
