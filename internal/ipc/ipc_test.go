package ipc

import (
	"context"
	"encoding/json"
	"path/filepath"
	"testing"
)

func TestUnixSocketRPCRoundtrip(t *testing.T) {
	sock := filepath.Join(t.TempDir(), "razer.sock")
	srv, err := Listen(sock, func(method string, params json.RawMessage) (any, error) {
		return map[string]string{"method": method, "status": "ok"}, nil
	})
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	go func() { _ = srv.Serve(ctx) }()

	var out map[string]string
	if err := Call(sock, "status", nil, &out); err != nil {
		t.Fatal(err)
	}
	if out["method"] != "status" || out["status"] != "ok" {
		t.Fatalf("unexpected RPC response: %+v", out)
	}
	_ = srv.Close()
}
