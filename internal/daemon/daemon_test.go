package daemon

import (
	"context"
	"encoding/json"
	"sync"
	"testing"
)

func TestDaemonConcurrentRPCActorRaceFree(t *testing.T) {
	d := New("", true)
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	go d.Run(ctx)

	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(idx int) {
			defer wg.Done()
			stage := (idx % 3) + 1
			p, _ := json.Marshal(map[string]int{"stage": stage})
			if _, err := d.HandleRPC("dpi.set_stage", p); err != nil {
				t.Errorf("dpi.set_stage failed: %v", err)
			}
			if _, err := d.HandleRPC("status", nil); err != nil {
				t.Errorf("status failed: %v", err)
			}
		}(i)
	}
	wg.Wait()

	snap, err := d.Snapshot()
	if err != nil {
		t.Fatal(err)
	}
	if snap.TotalCaptures != 5000 || !snap.DeviceState.IsConnected {
		t.Fatalf("unexpected daemon snapshot: %+v", snap)
	}
}
