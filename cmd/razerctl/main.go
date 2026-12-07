package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strconv"

	"github.com/WXK-AI/razer-viper-control/internal/hardware"
	"github.com/WXK-AI/razer-viper-control/internal/hid"
	"github.com/WXK-AI/razer-viper-control/internal/ipc"
	"github.com/WXK-AI/razer-viper-control/internal/models"
)

func main() {
	sock := flag.String("socket", filepath.Join(os.TempDir(), "razer-viperd.sock"), "Daemon Unix socket path")
	flag.Parse()
	args := flag.Args()
	cmd := "status"
	if len(args) > 0 {
		cmd = args[0]
	}

	switch cmd {
	case "status":
		var out json.RawMessage
		if err := ipc.Call(*sock, "status", nil, &out); err == nil {
			fmt.Println(string(out))
			return
		}
		t := hid.OpenBestAvailable(true)
		c := hardware.NewCommandClient(t)
		st, err := c.ReadState()
		if err != nil {
			fmt.Fprintf(os.Stderr, "error: %v\n", err)
			os.Exit(1)
		}
		bat := uint8(0)
		if st.BatteryPercent != nil {
			bat = *st.BatteryPercent
		}
		fmt.Printf("%s | connected=%v | battery=%d%% | dpi=%dx%d | polling=%d Hz\n",
			models.ProductName, st.IsConnected, bat, *st.DPIX, *st.DPIY, *st.PollingRateHz)
	case "dpi":
		if len(args) < 2 {
			fmt.Fprintln(os.Stderr, "usage: razerctl dpi <stage 1..5>")
			os.Exit(2)
		}
		stage, err := strconv.Atoi(args[1])
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
		var out json.RawMessage
		if err := ipc.Call(*sock, "dpi.set_stage", map[string]int{"stage": stage}, &out); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
		fmt.Println(string(out))
	case "polling":
		if len(args) < 2 {
			fmt.Fprintln(os.Stderr, "usage: razerctl polling <125|500|1000>")
			os.Exit(2)
		}
		hz, err := strconv.Atoi(args[1])
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
		var out json.RawMessage
		if err := ipc.Call(*sock, "polling.set", map[string]int{"hz": hz}, &out); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
		fmt.Println(string(out))
	default:
		fmt.Fprintf(os.Stderr, "unknown command: %s\n", cmd)
		os.Exit(2)
	}
}
