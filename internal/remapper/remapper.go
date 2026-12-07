package remapper

import (
	"math"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

type ButtonEventKind uint8

const (
	ButtonDown ButtonEventKind = iota
	ButtonUp
)

type RemapOutcomeKind uint8

const (
	OutcomePassThrough RemapOutcomeKind = iota
	OutcomeConsume
	OutcomePostMouse
	OutcomeFireOneShot
)

type RemapOutcome struct {
	Kind      RemapOutcomeKind
	Target    models.MouseButtonTarget
	IsDown    bool
	OneShot   models.ButtonAction
}

// ButtonRemapSession owns active synthetic holds with reference counting so
// many-to-one physical mappings never orphan or double-release virtual mouse buttons.
type ButtonRemapSession struct {
	activeHolds [5]int // Indexed 0..4 by mouseTargetIndex
	capturedSet uint32 // Bitmask of captured physical controls
}

func targetIndex(t models.MouseButtonTarget) int {
	switch t {
	case models.TargetLeft:
		return 0
	case models.TargetRight:
		return 1
	case models.TargetMiddle:
		return 2
	case models.TargetBack:
		return 3
	case models.TargetFwd:
		return 4
	default:
		return 0
	}
}

func controlBit(c models.PhysicalControl) uint32 {
	switch c {
	case models.ControlLeftClick:
		return 1 << 0
	case models.ControlRightClick:
		return 1 << 1
	case models.ControlWheelClick:
		return 1 << 2
	case models.ControlSideButton1:
		return 1 << 3
	case models.ControlSideButton2:
		return 1 << 4
	case models.ControlDPIButton:
		return 1 << 5
	default:
		return 1 << 6
	}
}

func (s *ButtonRemapSession) Handle(ctrl models.PhysicalControl, kind ButtonEventKind, mappings map[models.PhysicalControl]models.ButtonAction) RemapOutcome {
	act, ok := mappings[ctrl]
	if !ok {
		act = models.ButtonAction{Type: "passthrough"}
	}
	bit := controlBit(ctrl)
	switch act.Type {
	case "passthrough", "":
		return RemapOutcome{Kind: OutcomePassThrough}
	case "disabled":
		if kind == ButtonDown {
			s.capturedSet |= bit
		} else {
			s.capturedSet &^= bit
		}
		return RemapOutcome{Kind: OutcomeConsume}
	case "leftClick", "rightClick", "middleClick", "mouseButton":
		target := act.MouseButton
		if act.Type == "leftClick" {
			target = models.TargetLeft
		} else if act.Type == "rightClick" {
			target = models.TargetRight
		} else if act.Type == "middleClick" {
			target = models.TargetMiddle
		}
		idx := targetIndex(target)
		if kind == ButtonDown {
			s.capturedSet |= bit
			s.activeHolds[idx]++
			if s.activeHolds[idx] == 1 {
				return RemapOutcome{Kind: OutcomePostMouse, Target: target, IsDown: true}
			}
			return RemapOutcome{Kind: OutcomeConsume}
		}
		s.capturedSet &^= bit
		if s.activeHolds[idx] > 0 {
			s.activeHolds[idx]--
			if s.activeHolds[idx] == 0 {
				return RemapOutcome{Kind: OutcomePostMouse, Target: target, IsDown: false}
			}
		}
		return RemapOutcome{Kind: OutcomeConsume}
	default:
		if kind == ButtonDown {
			s.capturedSet |= bit
			return RemapOutcome{Kind: OutcomeFireOneShot, OneShot: act}
		}
		s.capturedSet &^= bit
		return RemapOutcome{Kind: OutcomeConsume}
	}
}

func (s *ButtonRemapSession) ReleaseAllHolds() []models.MouseButtonTarget {
	targets := []models.MouseButtonTarget{
		models.TargetLeft, models.TargetRight, models.TargetMiddle, models.TargetBack, models.TargetFwd,
	}
	var out []models.MouseButtonTarget
	for i := range s.activeHolds {
		if s.activeHolds[i] > 0 {
			out = append(out, targets[i])
			s.activeHolds[i] = 0
		}
	}
	s.capturedSet = 0
	return out
}

type TapDisableCircuitBreaker struct {
	WindowSec  float64
	MaxInWin   int
	Timestamps []float64
	Tripped    bool
}

func NewTapDisableCircuitBreaker() TapDisableCircuitBreaker {
	return TapDisableCircuitBreaker{WindowSec: 10.0, MaxInWin: 3}
}

// RecordDisable returns true when the breaker trips open (3rd disable in 10s).
func (cb *TapDisableCircuitBreaker) RecordDisable(nowSec float64) bool {
	if cb.Tripped {
		return true
	}
	kept := cb.Timestamps[:0]
	for _, ts := range cb.Timestamps {
		if nowSec-ts <= cb.WindowSec {
			kept = append(kept, ts)
		}
	}
	kept = append(kept, nowSec)
	cb.Timestamps = kept
	if len(cb.Timestamps) >= cb.MaxInWin {
		cb.Tripped = true
	}
	return cb.Tripped
}

type ScrollDeltaScaler struct {
	remainder float64
}

func (s *ScrollDeltaScaler) Scale(raw int64, multiplier float64, invert bool) int64 {
	if raw == 0 {
		return 0
	}
	dir := 1.0
	if invert {
		dir = -1.0
	}
	exact := float64(raw)*multiplier*dir + s.remainder
	if exact*s.remainder < 0 {
		exact = float64(raw) * multiplier * dir
	}
	rounded := math.Trunc(exact)
	s.remainder = exact - rounded
	return int64(rounded)
}

type ScrollActionThrottle struct {
	MinIntervalSec float64
	lastTimeSec    float64
	lastSign       int
}

func (t *ScrollActionThrottle) ShouldFire(sign int, nowSec float64) bool {
	if sign == 0 {
		return false
	}
	if sign != t.lastSign || (nowSec-t.lastTimeSec) >= t.MinIntervalSec {
		t.lastSign = sign
		t.lastTimeSec = nowSec
		return true
	}
	return false
}
