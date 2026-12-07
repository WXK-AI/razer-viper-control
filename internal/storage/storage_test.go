package storage

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

func TestStoreQuarantinesCorruptAndPortabilityDisarmsRemapper(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "profiles.json")
	if err := os.WriteFile(path, []byte("{bad json"), 0o600); err != nil {
		t.Fatal(err)
	}
	st := NewStore(path)
	out := st.LoadOrRecover()
	if out.Kind != LoadRecovered {
		t.Fatalf("expected LoadRecovered, got %s", out.Kind)
	}
	if _, err := os.Stat(path + ".corrupt"); err != nil {
		t.Fatalf("expected .corrupt quarantine file: %v", err)
	}

	p := models.NewMouseProfile("UnsafeImport", []uint16{800, 1600}, 2, 1000)
	p.RemapperEnabled = true
	b := models.ProfileBundle{SchemaVersion: 2, SelectedProfileID: p.ID, Profiles: []models.MouseProfile{p}}
	raw, err := ExportBundleJSON(&b)
	if err != nil {
		t.Fatal(err)
	}
	res, err := ImportBundle(raw, &out.Bundle, ImportMerge)
	if err != nil {
		t.Fatal(err)
	}
	if res.ImportedCount != 1 || len(res.Warnings) == 0 {
		t.Fatalf("expected 1 imported profile and disarm warning")
	}
	if res.Bundle.Profiles[len(res.Bundle.Profiles)-1].RemapperEnabled {
		t.Fatalf("expected imported profile remapperEnabled to be disarmed")
	}
}
