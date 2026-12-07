//go:build !darwin || !cgo

package hid

import "github.com/WXK-AI/razer-viper-control/internal/hardware"

type Permissions struct {
	InputMonitoring   bool `json:"inputMonitoring"`
	AccessibilityPost bool `json:"accessibilityPost"`
}

func QueryPermissions() Permissions {
	return Permissions{InputMonitoring: true, AccessibilityPost: true}
}

func OpenBestAvailable(forceSim bool) hardware.Transport {
	_ = forceSim
	return hardware.NewMockViperDevice()
}
