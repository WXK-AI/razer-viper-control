package validation

import (
	"errors"
	"net/url"
	"path/filepath"
	"strings"

	"github.com/WXK-AI/razer-viper-control/internal/models"
	"github.com/WXK-AI/razer-viper-control/internal/protocol"
)

const (
	MaxFileBytes         = 1_048_576
	MaxProfiles          = 50
	MaxProfileNameBytes  = 256
	MaxURLBytes          = 2048
	MaxAppPathBytes      = 4096
	AllowedModMask       = 0x001E_0000
	MaxVirtualKeyCode    = 127
)

var (
	ErrInvalidProfileCount = errors.New("profile count out of bounds 1..50")
	ErrDuplicateProfileID  = errors.New("duplicate profile id")
	ErrInvalidSelection    = errors.New("selectedProfileId does not match any profile")
	ErrInvalidProfileName  = errors.New("profile name blank or exceeds 256 UTF-8 bytes")
	ErrInvalidShortcut     = errors.New("invalid keyboard shortcut modifier mask or keycode")
	ErrInvalidURL          = errors.New("URL must use http or https with non-empty host")
	ErrInvalidAppPath      = errors.New("app path must be clean absolute .app bundle")
	ErrInvalidBundleID     = errors.New("invalid macOS bundle identifier")
)

type MappingWarning string

const (
	WarningPrimaryClickUnavailable   MappingWarning = "No control produces Left Click"
	WarningSecondaryClickUnavailable MappingWarning = "No control produces Right Click"
)

func ValidateProfile(p *models.MouseProfile) error {
	trimmed := strings.TrimSpace(p.Name)
	if trimmed == "" || len([]byte(p.Name)) > MaxProfileNameBytes {
		return ErrInvalidProfileName
	}
	if len(p.DPIStages) < 1 || len(p.DPIStages) > models.MaxDPIStages {
		return protocol.ErrInvalidStageCount
	}
	if p.ActiveStage < 1 || p.ActiveStage > len(p.DPIStages) {
		return protocol.ErrInvalidActiveStage
	}
	for _, x := range p.DPIStages {
		if err := protocol.ValidateDPI(x); err != nil {
			return err
		}
	}
	if len(p.DPIStagesY) > 0 {
		if len(p.DPIStagesY) != len(p.DPIStages) {
			return protocol.ErrStageCountMismatch
		}
		for _, y := range p.DPIStagesY {
			if err := protocol.ValidateDPI(y); err != nil {
				return err
			}
		}
	}
	switch p.PollingRateHz {
	case 125, 500, 1000:
	default:
		return protocol.ErrUnsupportedPolling
	}
	for _, act := range p.ButtonMappings {
		if err := ValidateButtonAction(act); err != nil {
			return err
		}
	}
	for _, bid := range p.AssociatedAppBundleIDs {
		if strings.TrimSpace(bid) == "" || !strings.Contains(bid, ".") || strings.ContainsAny(bid, " \t\n/") {
			return ErrInvalidBundleID
		}
	}
	return nil
}

func ValidateButtonAction(a models.ButtonAction) error {
	switch a.Type {
	case "keyboardShortcut":
		if a.Shortcut == nil || a.Shortcut.KeyCode > MaxVirtualKeyCode || (a.Shortcut.ModifierFlags & ^uint64(AllowedModMask)) != 0 {
			return ErrInvalidShortcut
		}
	case "openURL":
		if len([]byte(a.URL)) > MaxURLBytes {
			return ErrInvalidURL
		}
		u, err := url.Parse(a.URL)
		if err != nil || (u.Scheme != "http" && u.Scheme != "https") || u.Host == "" {
			return ErrInvalidURL
		}
	case "openApp":
		if len([]byte(a.AppPath)) > MaxAppPathBytes || !strings.HasPrefix(a.AppPath, "/") || filepath.Clean(a.AppPath) != a.AppPath || !strings.HasSuffix(a.AppPath, ".app") {
			return ErrInvalidAppPath
		}
	}
	return nil
}

func ValidateBundle(b *models.ProfileBundle) error {
	if len(b.Profiles) < 1 || len(b.Profiles) > MaxProfiles {
		return ErrInvalidProfileCount
	}
	seen := make(map[string]struct{}, len(b.Profiles))
	foundSel := b.SelectedProfileID == ""
	for i := range b.Profiles {
		p := &b.Profiles[i]
		if _, dup := seen[p.ID]; dup {
			return ErrDuplicateProfileID
		}
		seen[p.ID] = struct{}{}
		if p.ID == b.SelectedProfileID {
			foundSel = true
		}
		if err := ValidateProfile(p); err != nil {
			return err
		}
	}
	if !foundSel {
		return ErrInvalidSelection
	}
	return nil
}

func MappingWarnings(p *models.MouseProfile) []MappingWarning {
	hasLeft, hasRight := false, false
	check := func(c models.PhysicalControl, target string) bool {
		act, ok := p.ButtonMappings[c]
		if !ok {
			return (c == models.ControlLeftClick && target == "left") || (c == models.ControlRightClick && target == "right")
		}
		switch act.Type {
		case "passthrough", "":
			return (c == models.ControlLeftClick && target == "left") || (c == models.ControlRightClick && target == "right")
		case "leftClick":
			return target == "left"
		case "rightClick":
			return target == "right"
		case "mouseButton":
			return string(act.MouseButton) == target
		default:
			return false
		}
	}
	for _, c := range models.AssignableControls {
		if check(c, "left") {
			hasLeft = true
		}
		if check(c, "right") {
			hasRight = true
		}
	}
	var w []MappingWarning
	if !hasLeft {
		w = append(w, WarningPrimaryClickUnavailable)
	}
	if !hasRight {
		w = append(w, WarningSecondaryClickUnavailable)
	}
	return w
}
