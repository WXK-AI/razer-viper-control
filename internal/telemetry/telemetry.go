package telemetry

import "github.com/WXK-AI/razer-viper-control/internal/models"

func AdaptivePollIntervalSeconds(connected, visible, monitorHealthy, forceIdle bool) int {
	if !connected {
		if monitorHealthy {
			return 60
		}
		return 15
	}
	if visible && !forceIdle {
		return 5
	}
	return 30
}

type BatterySample struct {
	Percent   uint8 `json:"percent"`
	Charging  bool  `json:"charging"`
	Timestamp int64 `json:"timestamp"`
}

type BatteryHistoryStore struct {
	Capacity int
	Samples  []BatterySample
}

func NewBatteryHistoryStore(capacity int) *BatteryHistoryStore {
	if capacity <= 0 {
		capacity = 60
	}
	return &BatteryHistoryStore{Capacity: capacity, Samples: make([]BatterySample, 0, capacity)}
}

func (s *BatteryHistoryStore) Record(pct uint8, charging bool, ts int64) {
	if len(s.Samples) >= s.Capacity {
		copy(s.Samples, s.Samples[1:])
		s.Samples = s.Samples[:len(s.Samples)-1]
	}
	s.Samples = append(s.Samples, BatterySample{Percent: pct, Charging: charging, Timestamp: ts})
}

func (s *BatteryHistoryStore) EstimatedDrainPerHour() (float64, bool) {
	if len(s.Samples) < 2 {
		return 0, false
	}
	first := s.Samples[0]
	last := s.Samples[len(s.Samples)-1]
	dt := last.Timestamp - first.Timestamp
	if dt <= 0 || last.Charging || first.Charging {
		return 0, false
	}
	dp := float64(first.Percent) - float64(last.Percent)
	if dp <= 0 {
		return 0, false
	}
	return (dp / float64(dt)) * 3600.0, true
}

type AppSwitchCoordinator struct {
	revertProfileID string
	activeRuleID    string
}

type SwitchDecision struct {
	Changed        bool
	TargetProfile  string
	TriggerAppName string
	IsAutoRevert   bool
}

func (c *AppSwitchCoordinator) RecordManualSelection(id string) {
	c.revertProfileID = id
	c.activeRuleID = ""
}

func (c *AppSwitchCoordinator) HandleActivatedApp(bundleID, appName string, profiles []models.MouseProfile, currentID string, enabled bool, selfBundleID string) SwitchDecision {
	if !enabled || bundleID == "" || bundleID == selfBundleID {
		return SwitchDecision{}
	}
	if c.revertProfileID == "" && currentID != "" {
		c.revertProfileID = currentID
	}
	for i := range profiles {
		for _, linked := range profiles[i].AssociatedAppBundleIDs {
			if linked == bundleID {
				c.activeRuleID = profiles[i].ID
				if profiles[i].ID == currentID {
					return SwitchDecision{}
				}
				return SwitchDecision{
					Changed:        true,
					TargetProfile:  profiles[i].ID,
					TriggerAppName: appName,
				}
			}
		}
	}
	if c.activeRuleID != "" && c.revertProfileID != "" && c.revertProfileID != currentID {
		rev := c.revertProfileID
		c.activeRuleID = ""
		return SwitchDecision{
			Changed:       true,
			TargetProfile: rev,
			IsAutoRevert:  true,
		}
	}
	return SwitchDecision{}
}
