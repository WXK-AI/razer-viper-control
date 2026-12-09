#!/usr/bin/env bash
set -euo pipefail

# Build, test, benchmark, download CI artifacts, and launch any of the 6 Razer Viper Control
# architectures on macOS using isolated git worktrees (leaving your working tree untouched).

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WT_BASE="/tmp/razer-mac-wt"
APP_OUT="/tmp/razer-mac-apps"
CI_OUT="/tmp/razer-mac-ci-artifacts"
REPO_SLUG="WXK-AI/razer-viper-control"

ARCH_LIST=(swift go cpui nsh gpui gpui-fast)

usage() {
  cat <<'EOF'
Usage: bash scripts/test-on-mac.sh [OPTIONS]

Options:
  --list                     List all 6 architecture branches and required macOS toolchains
  --arch <target>            Test & package target on macOS:
                             all | swift | go | cpui | nsh | gpui | gpui-fast
  --launch <target>          Build (if missing) and open the macOS .app / UI for one target
  --download-ci              Download pre-built macos-15 .app artifacts from GitHub Actions
  -h, --help                 Show this help message

Examples:
  bash scripts/test-on-mac.sh --list
  bash scripts/test-on-mac.sh --download-ci
  bash scripts/test-on-mac.sh --arch all
  bash scripts/test-on-mac.sh --launch gpui
  bash scripts/test-on-mac.sh --launch go
EOF
}

branch_for() {
  case "$1" in
    swift) echo "arch/swift-swiftui-appkit" ;;
    go) echo "arch/go-daemon-ui" ;;
    cpui) echo "arch/rust-cpui" ;;
    nsh) echo "arch/rust-nsh" ;;
    gpui) echo "arch/rust-gpui" ;;
    gpui-fast) echo "arch/rust-gpui-fast" ;;
    *)
      echo "Unknown architecture '$1'. Valid: ${ARCH_LIST[*]}" >&2
      exit 2
      ;;
  esac
}

app_name_for() {
  case "$1" in
    swift) echo "RazerMenuBarApp" ;;
    go) echo "RazerViperControl-Go" ;;
    cpui) echo "RazerViperControl-CPUI" ;;
    nsh) echo "RazerViperControl-NSH" ;;
    gpui) echo "RazerViperControl-GPUI" ;;
    gpui-fast) echo "RazerViperControl-GPUI-Fast" ;;
  esac
}

ci_artifact_for() {
  case "$1" in
    swift) echo "RazerViperControl-Swift-macos" ;;
    go) echo "RazerViperControl-Go-macos" ;;
    cpui) echo "RazerViperControl-CPUI-macos" ;;
    nsh) echo "RazerViperControl-NSH-macos" ;;
    gpui) echo "RazerViperControl-GPUI-macos" ;;
    gpui-fast) echo "RazerViperControl-GPUI-Fast-macos" ;;
  esac
}

cleanup_all_worktrees() {
  if [[ -d "$WT_BASE" ]]; then
    for d in "$WT_BASE"/*; do
      [[ -e "$d" ]] || continue
      git -C "$ROOT" worktree remove --force "$d" >/dev/null 2>&1 || rm -rf "$d"
    done
    git -C "$ROOT" worktree prune >/dev/null 2>&1 || true
    rmdir "$WT_BASE" >/dev/null 2>&1 || true
  fi
}

trap cleanup_all_worktrees EXIT

prepare_worktree() {
  local arch="$1"
  local branch wt
  branch="$(branch_for "$arch")"
  wt="${WT_BASE}/${arch}"

  mkdir -p "$WT_BASE"
  if [[ -d "$wt" ]]; then
    git -C "$ROOT" worktree remove --force "$wt" >/dev/null 2>&1 || rm -rf "$wt"
  fi
  git -C "$ROOT" worktree prune >/dev/null 2>&1 || true

  if git -C "$ROOT" show-ref --verify --quiet "refs/heads/${branch}"; then
    git -C "$ROOT" worktree add --detach "$wt" "$branch" >/dev/null
  elif git -C "$ROOT" show-ref --verify --quiet "refs/remotes/origin/${branch}"; then
    git -C "$ROOT" worktree add --detach "$wt" "origin/${branch}" >/dev/null
  else
    echo "Branch '${branch}' not found locally or on origin. Run 'git fetch origin' first." >&2
    exit 1
  fi
  echo "$wt"
}

list_arches() {
  cat <<'EOF'
Available Razer Viper Control architectures:
  swift      -> arch/swift-swiftui-appkit   (Xcode 15+ / Swift 5.9+ + xcodegen)
  go         -> arch/go-daemon-ui           (Go 1.24+ w/ CGO + macOS Command Line Tools)
  cpui       -> arch/rust-cpui              (Rust stable + Cargo)
  nsh        -> arch/rust-nsh               (Rust stable + Cargo; native macOS AppKit)
  gpui       -> arch/rust-gpui              (Rust stable + Cargo; Metal GPUI + gpui-tray)
  gpui-fast  -> arch/rust-gpui-fast         (Rust stable + Cargo; Metal GPUI Fast retained-mode)
EOF
}

check_macos() {
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "This command must run on macOS (Darwin); current OS is $(uname -s)." >&2
    exit 1
  fi
}

probe_live_viper_macos() {
  if ioreg -p IOUSB -l 2>/dev/null | grep -qi "1532"; then
    echo "Hardware check: USB Razer device (VID 0x1532) detected on IORegistry."
  else
    echo "Hardware check: Razer Viper V3 HyperSpeed not attached (apps will use simulator fallback)."
  fi
}

measure_time_l_rss_kb() {
  local logfile="$1"
  awk '/maximum resident set size/ { printf "%.0f", $1 / 1024; exit }' "$logfile" 2>/dev/null || echo "0"
}

SUMMARY_ROWS=()

run_one_arch() {
  local arch="$1"
  local wt app_name app_dir rss_log bin_size="N/A" peak_rss="N/A" status="PASS"
  app_name="$(app_name_for "$arch")"
  app_dir="${APP_OUT}/${app_name}.app"
  mkdir -p "$APP_OUT"

  echo ""
  echo "================================================================"
  echo "Testing & Packaging '${arch}' -> $(branch_for "$arch")"
  echo "================================================================"

  wt="$(prepare_worktree "$arch")"
  rss_log="/tmp/razer-mac-rss-${arch}.log"

  case "$arch" in
    swift)
      (
        cd "$wt"
        /usr/bin/time -l swift test 2>"$rss_log"
        if ! command -v xcodegen >/dev/null 2>&1; then
          echo "xcodegen missing; install with 'brew install xcodegen' to bundle Swift .app" >&2
          exit 1
        fi
        bash scripts/generate-xcodeproj.sh
        xcodebuild -scheme RazerMenuBarApp -configuration Release -derivedDataPath "$wt/build/MacDerivedData" build
        rm -rf "$app_dir"
        cp -R "$wt/build/MacDerivedData/Build/Products/Release/RazerMenuBarApp.app" "$app_dir"
      )
      if [[ -f "${app_dir}/Contents/MacOS/RazerMenuBarApp" ]]; then
        bin_size="$(stat -f%z "${app_dir}/Contents/MacOS/RazerMenuBarApp")"
      fi
      ;;
    go)
      (
        cd "$wt"
        /usr/bin/time -l go test -race -count=1 ./... 2>"$rss_log"
        go test -run='^$' -bench=. -benchmem -benchtime=200ms ./internal/bench/...
        bash scripts/install-mac.sh --output-dir "$APP_OUT"
      )
      if [[ -f "${app_dir}/Contents/MacOS/razerd" ]]; then
        bin_size="$(stat -f%z "${app_dir}/Contents/MacOS/razerd")"
      fi
      ;;
    cpui|nsh|gpui|gpui-fast)
      (
        cd "$wt"
        export CARGO_TARGET_DIR="/tmp/razer-mac-cargo/${arch}"
        /usr/bin/time -l cargo test --workspace --release 2>"$rss_log"
        bash scripts/install-mac.sh --output-dir "$APP_OUT"
        if [[ -x "${CARGO_TARGET_DIR}/release/razer-probe" ]]; then
          "${CARGO_TARGET_DIR}/release/razer-probe" status
        fi
      )
      if [[ -f "${app_dir}/Contents/MacOS/${app_name}" ]]; then
        bin_size="$(stat -f%z "${app_dir}/Contents/MacOS/${app_name}")"
      fi
      ;;
  esac

  git -C "$ROOT" worktree remove --force "$wt" >/dev/null 2>&1 || rm -rf "$wt"
  peak_rss="$(measure_time_l_rss_kb "$rss_log")"
  SUMMARY_ROWS+=("$(printf "%-10s | %-28s | %12s B | %10s KB | %s" "$arch" "${app_name}.app" "$bin_size" "$peak_rss" "$status")")
}

download_ci_artifacts() {
  if ! command -v gh >/dev/null 2>&1; then
    echo "GitHub CLI (gh) is required for --download-ci. Install with: brew install gh" >&2
    exit 1
  fi
  mkdir -p "$CI_OUT"
  echo "Downloading latest macOS artifacts from ${REPO_SLUG} into ${CI_OUT}..."
  for arch in "${ARCH_LIST[@]}"; do
    local branch art_name run_id dest
    branch="$(branch_for "$arch")"
    art_name="$(ci_artifact_for "$arch")"
    dest="${CI_OUT}/${arch}"
    rm -rf "$dest"
    mkdir -p "$dest"

    run_id="$(gh run list -R "$REPO_SLUG" --branch "$branch" --status success --limit 1 --json databaseId --jq '.[0].databaseId' 2>/dev/null || true)"
    if [[ -z "$run_id" || "$run_id" == "null" ]]; then
      echo "WARN: No successful CI run yet for branch '${branch}' (skipping ${art_name})."
      continue
    fi
    echo "Downloading ${art_name} from run ${run_id} (${branch})..."
    if gh run download "$run_id" -R "$REPO_SLUG" -n "$art_name" -D "$dest"; then
      local zipfile
      zipfile="$(find "$dest" -maxdepth 2 -name '*.zip' | head -n 1 || true)"
      if [[ -n "$zipfile" ]]; then
        ditto -x -k "$zipfile" "$dest" 2>/dev/null || unzip -qo "$zipfile" -d "$dest"
      fi
    fi
  done
  echo "Done. Extracted macOS apps under ${CI_OUT}:"
  find "$CI_OUT" -maxdepth 3 -name '*.app' -print
}

launch_arch() {
  local arch="$1"
  check_macos
  local app_name app_dir ci_app
  app_name="$(app_name_for "$arch")"
  app_dir="${APP_OUT}/${app_name}.app"
  ci_app="$(find "${CI_OUT}/${arch}" -maxdepth 3 -name "${app_name}.app" 2>/dev/null | head -n 1 || true)"

  if [[ ! -d "$app_dir" ]]; then
    if [[ -n "$ci_app" && -d "$ci_app" ]]; then
      app_dir="$ci_app"
    else
      echo "App bundle not built yet for '${arch}'; building now..."
      run_one_arch "$arch"
    fi
  fi

  probe_live_viper_macos
  if [[ "$arch" == "go" ]]; then
    local logf="/tmp/razerd-launch.log"
    echo "Starting razerd HTTP/SSE daemon in background (logs -> ${logf})..."
    pkill -f "RazerViperControl-Go.app/Contents/MacOS/razerd" >/dev/null 2>&1 || true
    nohup "${app_dir}/Contents/MacOS/razerd" -http 127.0.0.1:0 >"$logf" 2>&1 &
    local tries=0
    while [[ $tries -lt 30 ]] && ! grep -q "ui:" "$logf" 2>/dev/null; do
      sleep 0.1
      tries=$((tries + 1))
    done
    cat "$logf"
    local ui_url
    ui_url="$(awk '/ui:/ {print $2; exit}' "$logf" || true)"
    if [[ -n "$ui_url" ]]; then
      echo "Opening Go WebUI in default browser: ${ui_url}"
      open "$ui_url"
    fi
  else
    echo "Launching ${app_dir}..."
    open -n "$app_dir"
  fi
}

main() {
  if [[ $# -eq 0 ]]; then
    usage
    exit 0
  fi

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --list)
        list_arches
        exit 0
        ;;
      --download-ci)
        download_ci_artifacts
        exit 0
        ;;
      --arch)
        [[ $# -ge 2 ]] || { echo "--arch requires a value" >&2; exit 2; }
        check_macos
        probe_live_viper_macos
        if [[ "$2" == "all" ]]; then
          for a in "${ARCH_LIST[@]}"; do
            run_one_arch "$a"
          done
        else
          run_one_arch "$2"
        fi
        echo ""
        echo "==================== macOS Test & Bundle Summary ===================="
        for row in "${SUMMARY_ROWS[@]}"; do
          echo "$row"
        done
        exit 0
        ;;
      --launch)
        [[ $# -ge 2 ]] || { echo "--launch requires an architecture" >&2; exit 2; }
        launch_arch "$2"
        exit 0
        ;;
      -h|--help)
        usage
        exit 0
        ;;
      *)
        echo "Unknown option: $1" >&2
        usage
        exit 2
        ;;
    esac
  done
}

main "$@"
