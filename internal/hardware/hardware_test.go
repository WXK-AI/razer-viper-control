package hardware

import (
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

func TestCommandClientRetriesBusy(t *testing.T) {
	dev := NewMockViperDevice()
	dev.BusyRemaining = 3
	c := NewCommandClient(dev)
	st, err := c.ReadState()
	if err != nil {
		t.Fatalf("ReadState failed: %v", err)
	}
	if st.BatteryPercent == nil || *st.BatteryPercent != 84 {
		t.Fatalf("expected 84%%, got %v", st.BatteryPercent)
	}
	if st.DPIX == nil || *st.DPIX != 1600 {
		t.Fatalf("expected 1600 DPI, got %v", st.DPIX)
	}
}

func TestApplyProfileDiffOnlyAndGate(t *testing.T) {
	dev := NewMockViperDevice()
	c := NewCommandClient(dev)
	target := models.NewMouseProfile("Custom XY", []uint16{400, 800, 1600}, 2, 500)
	target.DPIStagesY = []uint16{450, 900, 1800}
	cap := c.ProbeWheelCapability()

	res, err := ApplyProfile(&target, c, cap, nil)
	if err != nil {
		t.Fatalf("ApplyProfile: %v", err)
	}
	if res.Kind != ApplyVerified {
		t.Fatalf("expected verified, got %+v", res)
	}
	// Second apply writes 0 registers
	dev.mu.Lock()
	dev.CommandLog = nil
	dev.mu.Unlock()
	res2, err := ApplyProfile(&target, c, cap, nil)
	if err != nil || res2.PlanCount != 0 {
		t.Fatalf("expected 0 writes on second apply, got %+v err=%v", res2, err)
	}

	gate := &LatestApplyGate{}
	g1 := gate.Issue()
	_ = gate.Issue()
	res3, err := ApplyProfile(&target, c, cap, func() bool { return gate.IsCurrent(g1) })
	if err != nil || res3.Kind != ApplySuperseded {
		t.Fatalf("expected superseded for stale gate, got %+v err=%v", res3, err)
	}
}
