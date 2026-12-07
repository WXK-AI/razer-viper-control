package webui

import (
	"bytes"
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/WXK-AI/razer-viper-control/internal/daemon"
)

func TestWebUIRequiresTokenAndHandlesRPC(t *testing.T) {
	d := daemon.New("", true)
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	go d.Run(ctx)

	srv := NewServer(d, "secret-test-token")

	// Unauthorized access blocked
	reqUnauth := httptest.NewRequest(http.MethodGet, "/", nil)
	recUnauth := httptest.NewRecorder()
	srv.Handler().ServeHTTP(recUnauth, reqUnauth)
	if recUnauth.Code != http.StatusUnauthorized {
		t.Fatalf("expected 401 without token, got %d", recUnauth.Code)
	}

	// Authorized HTML UI
	reqHTML := httptest.NewRequest(http.MethodGet, "/?token=secret-test-token", nil)
	recHTML := httptest.NewRecorder()
	srv.Handler().ServeHTTP(recHTML, reqHTML)
	if recHTML.Code != http.StatusOK || !bytes.Contains(recHTML.Body.Bytes(), []byte("VIPER V3")) {
		t.Fatalf("expected valid control center HTML, status=%d", recHTML.Code)
	}

	// Authorized RPC mutation
	body := bytes.NewBufferString(`{"method":"dpi.set_stage","params":{"stage":3}}`)
	reqRPC := httptest.NewRequest(http.MethodPost, "/api/rpc?token=secret-test-token", body)
	recRPC := httptest.NewRecorder()
	srv.Handler().ServeHTTP(recRPC, reqRPC)
	if recRPC.Code != http.StatusOK {
		t.Fatalf("expected 200 RPC, got %d", recRPC.Code)
	}
	var resp struct {
		Result daemon.Snapshot `json:"result"`
		Error  string          `json:"error"`
	}
	if err := json.Unmarshal(recRPC.Body.Bytes(), &resp); err != nil {
		t.Fatal(err)
	}
	if resp.Error != "" || resp.Result.Bundle.SelectedProfile().ActiveStage != 3 {
		t.Fatalf("unexpected RPC state: err=%s stage=%d", resp.Error, resp.Result.Bundle.SelectedProfile().ActiveStage)
	}
}
