package main

import (
	"context"
	"flag"
	"fmt"
	"log"
	"net"
	"net/http"
	"os"
	"os/signal"
	"path/filepath"
	"syscall"
	"time"

	"github.com/WXK-AI/razer-viper-control/internal/daemon"
	"github.com/WXK-AI/razer-viper-control/internal/ipc"
	"github.com/WXK-AI/razer-viper-control/internal/webui"
)

func defaultSupportDir() string {
	home, err := os.UserHomeDir()
	if err != nil {
		return filepath.Join(os.TempDir(), "razer-viper-control")
	}
	return filepath.Join(home, ".config", "razer-viper-control")
}

func main() {
	sockFlag := flag.String("socket", filepath.Join(os.TempDir(), "razer-viperd.sock"), "Unix domain socket path")
	httpAddr := flag.String("http", "127.0.0.1:0", "Localhost HTTP control UI bind address")
	profilePath := flag.String("profiles", filepath.Join(defaultSupportDir(), "profiles.json"), "Profiles JSON path")
	forceSim := flag.Bool("sim", false, "Force simulated Viper V3 device")
	flag.Parse()

	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	d := daemon.New(*profilePath, *forceSim)
	go d.Run(ctx)

	rpcSrv, err := ipc.Listen(*sockFlag, d.HandleRPC)
	if err != nil {
		log.Fatalf("ipc listen failed: %v", err)
	}
	defer rpcSrv.Close()
	go func() {
		if err := rpcSrv.Serve(ctx); err != nil {
			log.Printf("ipc serve error: %v", err)
		}
	}()

	web := webui.NewServer(d, "")
	ln, err := net.Listen("tcp", *httpAddr)
	if err != nil {
		log.Fatalf("http listen failed: %v", err)
	}
	httpSrv := &http.Server{Handler: web.Handler(), ReadHeaderTimeout: 5 * time.Second}
	go func() { _ = httpSrv.Serve(ln) }()

	fmt.Printf("razerd ready\n  socket: %s\n  ui:     http://%s/?token=%s\n", *sockFlag, ln.Addr().String(), web.Token())
	<-ctx.Done()
	shutCtx, cancel := context.WithTimeout(context.Background(), 2*time.Second)
	defer cancel()
	_ = httpSrv.Shutdown(shutCtx)
}
