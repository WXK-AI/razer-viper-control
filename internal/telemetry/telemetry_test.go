package telemetry

import (
	"math"
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

func TestAdaptivePollingAndAppSwitch(t *testing.T) {
	if got := AdaptivePollIntervalSeconds(true, true, true, false); got != 5 {
		t.Fatalf("expected 5s active, got %d", got)
	}
	if got := AdaptivePollIntervalSeconds(true, false, true, false); got != 30 {
		t.Fatalf("expected 30s idle, got %d", got)
	}
	st := NewBatteryHistoryStore(60)
	st.Record(90, false, 0)
	st.Record(85, false, 1800)
	drain, ok := st.EstimatedDrainPerHour()
	if !ok || math.Abs(drain-10.0) > 1e-6 {
		t.Fatalf("expected 10.0%%/hr drain, got %f ok=%v", drain, ok)
	}

	fps := models.NewMouseProfile("Valorant", []uint16{800}, 1, 1000)
	fps.AssociatedAppBundleIDs = []string{"com.riot.valorant"}
	work := models.NewMouseProfile("Work", []uint16{1600}, 1, 500)
	profiles := []models.MouseProfile{fps, work}
	var coord AppSwitchCoordinator
	d1 := coord.HandleActivatedApp("com.riot.valorant", "VALORANT", profiles, work.ID, true, "com.example.self")
	if !d1.Changed || d1.TargetProfile != fps.ID {
		t.Fatalf("expected switch to Valorant, got %+v", d1)
	}
	d2 := coord.HandleActivatedApp("com.apple.Safari", "Safari", profiles, fps.ID, true, "com.example.self")
	if !d2.Changed || d2.TargetProfile != work.ID || !d2.IsAutoRevert {
		t.Fatalf("expected revert to Work, got %+v", d2)
	}
}
