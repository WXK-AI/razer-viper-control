package storage

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"syscall"

	"github.com/WXK-AI/razer-viper-control/internal/models"
	"github.com/WXK-AI/razer-viper-control/internal/validation"
)

func DefaultBundle() models.ProfileBundle {
	def := models.NewMouseProfile("Default", []uint16{800, 1600, 3200}, 2, 1000)
	return models.ProfileBundle{
		SchemaVersion:     2,
		SelectedProfileID: def.ID,
		Profiles:          []models.MouseProfile{def},
	}
}

type LoadKind string

const (
	LoadOK        LoadKind = "loaded"
	LoadFirstRun  LoadKind = "firstRun"
	LoadRecovered LoadKind = "recoveredFromCorrupt"
)

type LoadOutcome struct {
	Kind           LoadKind
	Bundle         models.ProfileBundle
	QuarantinePath string
	Warning        string
}

type Store struct {
	Path string
}

func NewStore(path string) *Store {
	return &Store{Path: path}
}

func (s *Store) LoadOrRecover() LoadOutcome {
	dir := filepath.Dir(s.Path)
	if err := ensurePrivateDir(dir); err != nil {
		return LoadOutcome{Kind: LoadFirstRun, Bundle: DefaultBundle(), Warning: err.Error()}
	}

	raw, err := readRegularNoFollow(s.Path)
	if errors.Is(err, os.ErrNotExist) {
		b := DefaultBundle()
		_ = s.Save(&b)
		return LoadOutcome{Kind: LoadFirstRun, Bundle: b}
	}
	if err != nil {
		q := s.quarantine()
		b := DefaultBundle()
		_ = s.Save(&b)
		return LoadOutcome{Kind: LoadRecovered, Bundle: b, QuarantinePath: q, Warning: err.Error()}
	}

	var b models.ProfileBundle
	if err := json.Unmarshal(raw, &b); err != nil {
		q := s.quarantine()
		b = DefaultBundle()
		_ = s.Save(&b)
		return LoadOutcome{Kind: LoadRecovered, Bundle: b, QuarantinePath: q, Warning: err.Error()}
	}
	if b.SchemaVersion == 0 {
		b.SchemaVersion = 2
	}
	if err := validation.ValidateBundle(&b); err != nil {
		q := s.quarantine()
		b = DefaultBundle()
		_ = s.Save(&b)
		return LoadOutcome{Kind: LoadRecovered, Bundle: b, QuarantinePath: q, Warning: err.Error()}
	}
	return LoadOutcome{Kind: LoadOK, Bundle: b}
}

func (s *Store) Save(b *models.ProfileBundle) error {
	if err := validation.ValidateBundle(b); err != nil {
		return err
	}
	dir := filepath.Dir(s.Path)
	if err := ensurePrivateDir(dir); err != nil {
		return err
	}
	data, err := json.MarshalIndent(b, "", "  ")
	if err != nil {
		return err
	}
	tmp, err := os.CreateTemp(dir, ".profiles-*.tmp")
	if err != nil {
		return err
	}
	tmpPath := tmp.Name()
	if err := tmp.Chmod(0o600); err != nil {
		tmp.Close()
		os.Remove(tmpPath)
		return err
	}
	if _, err := tmp.Write(data); err != nil {
		tmp.Close()
		os.Remove(tmpPath)
		return err
	}
	if err := tmp.Close(); err != nil {
		os.Remove(tmpPath)
		return err
	}
	return os.Rename(tmpPath, s.Path)
}

func (s *Store) quarantine() string {
	dst := s.Path + ".corrupt"
	_ = os.Remove(dst)
	if err := os.Rename(s.Path, dst); err == nil {
		return dst
	}
	return ""
}

func ensurePrivateDir(dir string) error {
	if err := os.MkdirAll(dir, 0o700); err != nil {
		return err
	}
	fi, err := os.Lstat(dir)
	if err != nil {
		return err
	}
	if fi.Mode()&os.ModeSymlink != 0 || !fi.IsDir() {
		return fmt.Errorf("storage directory is symlink or non-directory: %s", dir)
	}
	return os.Chmod(dir, 0o700)
}

func readRegularNoFollow(path string) ([]byte, error) {
	fd, err := syscall.Open(path, syscall.O_RDONLY|syscall.O_NOFOLLOW, 0)
	if err != nil {
		return nil, err
	}
	f := os.NewFile(uintptr(fd), path)
	defer f.Close()
	fi, err := f.Stat()
	if err != nil {
		return nil, err
	}
	if !fi.Mode().IsRegular() {
		return nil, errors.New("profile store must be a regular file")
	}
	if fi.Size() > validation.MaxFileBytes {
		return nil, fmt.Errorf("profile file too large: %d bytes", fi.Size())
	}
	buf := make([]byte, fi.Size())
	_, err = f.Read(buf)
	return buf, err
}

type ImportMode string

const (
	ImportMerge      ImportMode = "merge"
	ImportReplaceAll ImportMode = "replaceAll"
)

type ImportResult struct {
	Bundle        models.ProfileBundle
	ImportedCount int
	Warnings      []string
}

func ExportBundleJSON(b *models.ProfileBundle) ([]byte, error) {
	return json.MarshalIndent(b, "", "  ")
}

// ImportBundle validates incoming JSON and forces remapperEnabled=false on every imported profile.
func ImportBundle(raw []byte, existing *models.ProfileBundle, mode ImportMode) (ImportResult, error) {
	if len(raw) > validation.MaxFileBytes {
		return ImportResult{}, errors.New("import payload exceeds 1 MB limit")
	}
	var inc models.ProfileBundle
	if err := json.Unmarshal(raw, &inc); err != nil {
		return ImportResult{}, err
	}
	if err := validation.ValidateBundle(&inc); err != nil {
		return ImportResult{}, err
	}
	var warnings []string
	disarmed := false
	for i := range inc.Profiles {
		if inc.Profiles[i].RemapperEnabled {
			inc.Profiles[i].RemapperEnabled = false
			disarmed = true
		}
	}
	if disarmed {
		warnings = append(warnings, "Remapper disabled for safety on imported profiles; re-enable manually.")
	}
	if mode == ImportReplaceAll {
		return ImportResult{Bundle: inc, ImportedCount: len(inc.Profiles), Warnings: warnings}, nil
	}
	merged := *existing
	merged.Profiles = append([]models.MouseProfile(nil), existing.Profiles...)
	for _, p := range inc.Profiles {
		cp := p.Clone()
		cp.ID = models.NewUUIDv4()
		merged.Profiles = append(merged.Profiles, cp)
	}
	return ImportResult{Bundle: merged, ImportedCount: len(inc.Profiles), Warnings: warnings}, nil
}
