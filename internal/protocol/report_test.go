package protocol

import "testing"

func TestReportLengthAndCRC(t *testing.T) {
	rep := GetBatteryLevel()
	b := rep.ToBytes()
	if len(b) != 90 {
		t.Fatalf("expected 90 bytes, got %d", len(b))
	}
	if !rep.HasValidCRC() {
		t.Fatalf("expected valid CRC")
	}
	round, err := FromBytes(b[:])
	if err != nil {
		t.Fatalf("FromBytes failed: %v", err)
	}
	if round != rep {
		t.Fatalf("roundtrip mismatch")
	}
}

func TestReportInvalidLengthAndDataSize(t *testing.T) {
	if _, err := FromBytes(make([]byte, 89)); err == nil {
		t.Fatalf("expected length error")
	}
	bad := make([]byte, 90)
	bad[5] = 81
	if _, err := FromBytes(bad); err == nil {
		t.Fatalf("expected data size error")
	}
}

func TestIndependentXYDPIStagesRoundtrip(t *testing.T) {
	stages := []DPIStageXY{{400, 450}, {800, 900}, {1600, 1800}, {3200, 3600}}
	rep, err := SetDPIStagesXY(3, stages)
	if err != nil {
		t.Fatalf("SetDPIStagesXY: %v", err)
	}
	if !rep.HasValidCRC() {
		t.Fatalf("invalid CRC")
	}
	var out [5]DPIStageXY
	active, count, err := rep.DecodeDPIStagesInto(out[:])
	if err != nil {
		t.Fatalf("DecodeDPIStagesInto: %v", err)
	}
	if active != 3 || count != 4 {
		t.Fatalf("unexpected active=%d count=%d", active, count)
	}
	for i := range stages {
		if out[i] != stages[i] {
			t.Fatalf("stage %d mismatch: got %+v want %+v", i, out[i], stages[i])
		}
	}
}

func TestPollingRateAndBatteryScaling(t *testing.T) {
	for _, hz := range []uint16{125, 500, 1000} {
		rep, err := SetPollingRate(hz)
		if err != nil {
			t.Fatalf("SetPollingRate(%d): %v", hz, err)
		}
		got, ok := rep.DecodePollingRateHz()
		if !ok || got != hz {
			t.Fatalf("decode polling rate mismatch: %d ok=%v", got, ok)
		}
	}
	if _, err := SetPollingRate(250); err == nil {
		t.Fatalf("expected error for 250 Hz")
	}
	bat := GetBatteryLevel()
	bat.Arguments[1] = 255
	if bat.DecodeBatteryPercent() != 100 {
		t.Fatalf("expected 100%%")
	}
	bat.Arguments[1] = 128
	if bat.DecodeBatteryPercent() != 50 {
		t.Fatalf("expected 50%%, got %d", bat.DecodeBatteryPercent())
	}
}
