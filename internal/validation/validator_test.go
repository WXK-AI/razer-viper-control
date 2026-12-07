package validation

import (
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

func TestSafetyValidatorRejectsUnsafeInputs(t *testing.T) {
	p := models.NewMouseProfile("   ", []uint16{800}, 1, 1000)
	if err := ValidateProfile(&p); err != ErrInvalidProfileName {
		t.Fatalf("expected ErrInvalidProfileName, got %v", err)
	}
	p.Name = "Valid"
	p.ButtonMappings[models.ControlSideButton1] = models.ButtonAction{Type: "openURL", URL: "javascript:alert(1)"}
	if err := ValidateProfile(&p); err != ErrInvalidURL {
		t.Fatalf("expected ErrInvalidURL, got %v", err)
	}
	p.ButtonMappings[models.ControlSideButton1] = models.ButtonAction{Type: "openApp", AppPath: "relative/App.app"}
	if err := ValidateProfile(&p); err != ErrInvalidAppPath {
		t.Fatalf("expected ErrInvalidAppPath, got %v", err)
	}
	p.ButtonMappings[models.ControlSideButton1] = models.ButtonAction{Type: "passthrough"}
	p.AssociatedAppBundleIDs = []string{"not_a_bundle"}
	if err := ValidateProfile(&p); err != ErrInvalidBundleID {
		t.Fatalf("expected ErrInvalidBundleID, got %v", err)
	}
}

func TestMappingWarningsDetectsLockout(t *testing.T) {
	p := models.NewMouseProfile("FPS", []uint16{800}, 1, 1000)
	if w := MappingWarnings(&p); len(w) != 0 {
		t.Fatalf("expected no warnings, got %v", w)
	}
	p.ButtonMappings[models.ControlLeftClick] = models.ButtonAction{Type: "disabled"}
	if w := MappingWarnings(&p); len(w) != 1 || w[0] != WarningPrimaryClickUnavailable {
		t.Fatalf("expected primary click warning, got %v", w)
	}
	p.ButtonMappings[models.ControlSideButton1] = models.ButtonAction{Type: "mouseButton", MouseButton: models.TargetLeft}
	if w := MappingWarnings(&p); len(w) != 0 {
		t.Fatalf("expected recovery of primary click warning, got %v", w)
	}
}
