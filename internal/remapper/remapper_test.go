package remapper

import (
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

func TestManyToOneRefcountedHolds(t *testing.T) {
	var s ButtonRemapSession
	m := map[models.PhysicalControl]models.ButtonAction{
		models.ControlSideButton1: {Type: "mouseButton", MouseButton: models.TargetLeft},
		models.ControlSideButton2: {Type: "mouseButton", MouseButton: models.TargetLeft},
	}
	o1 := s.Handle(models.ControlSideButton1, ButtonDown, m)
	if o1.Kind != OutcomePostMouse || !o1.IsDown || o1.Target != models.TargetLeft {
		t.Fatalf("expected initial left down, got %+v", o1)
	}
	o2 := s.Handle(models.ControlSideButton2, ButtonDown, m)
	if o2.Kind != OutcomeConsume {
		t.Fatalf("expected duplicate down consumed, got %+v", o2)
	}
	o3 := s.Handle(models.ControlSideButton1, ButtonUp, m)
	if o3.Kind != OutcomeConsume {
		t.Fatalf("expected first release consumed while other held, got %+v", o3)
	}
	o4 := s.Handle(models.ControlSideButton2, ButtonUp, m)
	if o4.Kind != OutcomePostMouse || o4.IsDown {
		t.Fatalf("expected final release left up, got %+v", o4)
	}
}

func TestScrollScalerAndCircuitBreaker(t *testing.T) {
	var sc ScrollDeltaScaler
	if g := sc.Scale(1, 0.5, false); g != 0 {
		t.Fatalf("expected 0, got %d", g)
	}
	if g := sc.Scale(1, 0.5, false); g != 1 {
		t.Fatalf("expected 1 from accumulated fraction, got %d", g)
	}
	if g := sc.Scale(2, 1.5, true); g != -3 {
		t.Fatalf("expected -3, got %d", g)
	}

	cb := NewTapDisableCircuitBreaker()
	if cb.RecordDisable(1.0) || cb.RecordDisable(5.0) {
		t.Fatalf("circuit breaker should not trip on 1st or 2nd disable")
	}
	if !cb.RecordDisable(9.0) {
		t.Fatalf("expected circuit breaker trip on 3rd disable within 10s")
	}
}
