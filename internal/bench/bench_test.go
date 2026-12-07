package bench

import (
	"bytes"
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/daemon"
	"github.com/WXK-AI/razer-viper-control/internal/hardware"
	"github.com/WXK-AI/razer-viper-control/internal/ipc"
	"github.com/WXK-AI/razer-viper-control/internal/models"
	"github.com/WXK-AI/razer-viper-control/internal/protocol"
	"github.com/WXK-AI/razer-viper-control/internal/remapper"
	"github.com/WXK-AI/razer-viper-control/internal/storage"
	"github.com/WXK-AI/razer-viper-control/internal/telemetry"
	"github.com/WXK-AI/razer-viper-control/internal/validation"
	"github.com/WXK-AI/razer-viper-control/internal/webui"
)

func BenchmarkReportEncodeDPIStagesXYCRC(b *testing.B) {
	stages := []protocol.DPIStageXY{{400, 450}, {800, 900}, {1600, 1800}, {3200, 3600}}
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		rep, err := protocol.SetDPIStagesXY(2, stages)
		if err != nil {
			b.Fatal(err)
		}
		_ = rep.ToBytes()
	}
}

func BenchmarkReportDecodeDPIStagesXY(b *testing.B) {
	stages := []protocol.DPIStageXY{{400, 450}, {800, 900}, {1600, 1800}, {3200, 3600}}
	rep, _ := protocol.SetDPIStagesXY(2, stages)
	raw := rep.ToBytes()
	var dst [5]protocol.DPIStageXY
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		parsed, err := protocol.FromBytes(raw[:])
		if err != nil {
			b.Fatal(err)
		}
		_, _, err = parsed.DecodeDPIStagesInto(dst[:])
		if err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkHardwareApplyDiffPlan(b *testing.B) {
	x, y, act, hz := uint16(800), uint16(800), 2, uint16(500)
	cur := models.DeviceState{
		IsConnected:    true,
		DPIX:           &x,
		DPIY:           &y,
		DPIStages:      []uint16{400, 800, 1600},
		DPIStagesY:     []uint16{400, 800, 1600},
		ActiveDPIStage: &act,
		PollingRateHz:  &hz,
	}
	target := models.NewMouseProfile("Competitive", []uint16{400, 800, 1600, 3200}, 3, 1000)
	target.DPIStagesY = []uint16{450, 900, 1800, 3600}
	var wheelCur models.HardwareWheelSettings
	var cap models.WheelHardwareCapability
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		plan := hardware.BuildApplyPlan(cur, &target, wheelCur, cap)
		if len(plan) == 0 {
			b.Fatal("empty plan")
		}
	}
}

func BenchmarkRemapperButtonDispatchHotpath(b *testing.B) {
	var sess remapper.ButtonRemapSession
	m := map[models.PhysicalControl]models.ButtonAction{
		models.ControlSideButton1: {Type: "mouseButton", MouseButton: models.TargetRight},
		models.ControlSideButton2: {Type: "keyboardShortcut", Shortcut: &models.MacOSShortcutPresets[0].Shortcut},
	}
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		_ = sess.Handle(models.ControlSideButton1, remapper.ButtonDown, m)
		_ = sess.Handle(models.ControlSideButton1, remapper.ButtonUp, m)
	}
}

func BenchmarkRemapperScrollScaleHotpath(b *testing.B) {
	var vLine, vPoint, hLine, hPoint remapper.ScrollDeltaScaler
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		_ = vLine.Scale(1, 1.35, false)
		_ = vPoint.Scale(12, 1.35, false)
		_ = hLine.Scale(0, 1.35, false)
		_ = hPoint.Scale(0, 1.35, false)
	}
}

func BenchmarkProfileSafetyValidate(b *testing.B) {
	target := models.NewMouseProfile("Competitive", []uint16{400, 800, 1600, 3200}, 3, 1000)
	target.DPIStagesY = []uint16{450, 900, 1800, 3600}
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		if err := validation.ValidateProfile(&target); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkProfileJSONRoundtrip(b *testing.B) {
	bundle := storage.DefaultBundle()
	raw, _ := storage.ExportBundleJSON(&bundle)
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		if _, err := storage.ImportBundle(raw, &bundle, storage.ImportReplaceAll); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkBatteryHistoryRecordAndEstimate(b *testing.B) {
	bh := telemetry.NewBatteryHistoryStore(60)
	var ts int64 = 1000
	b.ReportAllocs()
	for i := 0; i < b.N; i++ {
		ts += 60
		bh.Record(uint8(ts%100), false, ts)
		_, _ = bh.EstimatedDrainPerHour()
	}
}

func BenchmarkIPCStatusRoundtrip(b *testing.B) {
	d := daemon.New("", true)
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	go d.Run(ctx)
	sock := filepath.Join(b.TempDir(), "bench.sock")
	srv, err := ipc.Listen(sock, d.HandleRPC)
	if err != nil {
		b.Fatal(err)
	}
	go func() { _ = srv.Serve(ctx) }()
	defer srv.Close()

	var out daemon.Snapshot
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := ipc.Call(sock, "status", nil, &out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkWebUIStatusAPI(b *testing.B) {
	d := daemon.New("", true)
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	go d.Run(ctx)
	srv := webui.NewServer(d, "tok")
	payload := []byte(`{"method":"status","params":{}}`)
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		req := httptest.NewRequest(http.MethodPost, "/api/rpc?token=tok", bytes.NewReader(payload))
		rec := httptest.NewRecorder()
		srv.Handler().ServeHTTP(rec, req)
		if rec.Code != http.StatusOK {
			b.Fatalf("status=%d", rec.Code)
		}
		var tmp map[string]any
		_ = json.Unmarshal(rec.Body.Bytes(), &tmp)
	}
}
