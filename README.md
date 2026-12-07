<p align="center">
  <img src="docs/icon.png" alt="Razer Viper Control icon" width="128" height="128">
</p>

<h1 align="center">Razer Viper Control</h1>

<p align="center">
  Native macOS menu bar app for the <strong>Razer Viper V3 HyperSpeed</strong> (<code>1532:00B8</code>)
</p>

<p align="center">
  <strong>macOS 13+</strong> · <strong>Apple Silicon (arm64)</strong> · <strong>Swift 5.9</strong> · <strong>MIT License</strong>
</p>

<p align="center">
  Configure DPI, polling rate, profiles, and software input remapping — without Razer Synapse.
</p>

> **Disclaimer:** Community project — not affiliated with or endorsed by Razer Inc. Protocol behavior is based on [OpenRazer](https://github.com/openrazer/openrazer) documentation, implemented as fresh Swift over user-space `IOHID` feature reports.

---

## Download

Get the latest release from **[GitHub Releases](https://github.com/WXK-AI/razer-viper-control/releases)**.

> **Every published release is an unnotarized pre-release.** Assets are ad-hoc signed and **not notarized by Apple**, so they are marked pre-release (never served as `latest`) and every archive contains an `UNNOTARIZED_TEST_BUILD.txt` marker. Verify what you download against `SHA256SUMS.txt` and read [First launch and Gatekeeper](#first-launch-and-gatekeeper) before installing.

| Asset | Purpose |
|-------|---------|
| `RazerMenuBarApp-macOS.dmg` | **Recommended** — drag-and-drop install |
| `RazerMenuBarApp-macOS.zip` | Alternate zip install |
| `RazerProbeCLI-macOS.zip` | Optional command-line diagnostics |
| `SHA256SUMS.txt` | Checksums for all release files |

---

## Features

- **Quick-control menu bar popover** — configurable status readout (icon, battery %, DPI, or profile), inline profile chips, one-click DPI stage selector, polling rate toggle, live battery bar, and remapper quick controls
- **Control Center (`NavigationSplitView`)** — sidebar sections for Overview, Performance, Buttons, Wheel, Profiles, and Diagnostics with live hardware sync diff indicator
- **Interactive mouse button map** — clickable top-down Razer Viper V3 HyperSpeed diagram with inline inspector, macOS shortcut presets (`⌘[`, `⌘]`, Mission Control, Spaces, etc.), keystroke recorder, app launcher, and URL actions
- **Precision DPI & polling control** — interactive DPI stage curve chart, 50-DPI sliders, independent X / Y DPI axis tuning, quick presets, and 125 / 500 / 1000 Hz polling rate cards
- **Per-app auto-profile switching** — bind profiles to macOS applications (`NSWorkspace` frontmost app observer) with automatic base-profile revert
- **Floating on-screen HUD** — sleek non-activating overlay when cycling DPI stages, switching profiles, or triggering emergency pause (**⌃⌥⌘R**)
- **Adaptive HID polling & telemetry** — scales background polling from 5s (active UI) to 30s (power-saving idle) with event-driven removal detection, battery sparkline history, and drain-rate estimation
- **Profile presets & portability** — built-in presets, duplication, custom icons/accents, and safety-validated JSON import/export
- **Software remapping & scroll tuning** — session-wide `CGEvent` tap with hold recovery, circuit breaker, scroll speed/direction/Shift-to-horizontal tuning, and optional hardware wheel controls
- **Diagnostics & CLI** — opt-in memory-only live input capture with filtering, wheel capability probe, quarantine restore, and `RazerProbeCLI`

---

## Install (DMG)

1. Download `RazerMenuBarApp-macOS.dmg` from [Releases](https://github.com/WXK-AI/razer-viper-control/releases) and open it.
2. Drag **RazerMenuBarApp** to the **Applications** folder (shortcut on the right).
3. Eject the disk image.
4. Open **Applications** and launch **RazerMenuBarApp**.
5. Grant **Input Monitoring** and **Accessibility** when prompted (Settings → Diagnostics has shortcuts).

### First launch and Gatekeeper

GitHub CI currently publishes **ad-hoc signed** arm64 builds (not notarized). macOS may block the first launch:

- **Right-click** the app → **Open** → **Open** again, or
- **System Settings → Privacy & Security** → **Open Anyway**

After the first successful launch, double-click works normally.

The same applies when sharing a self-built unsigned/ad-hoc DMG (`make release-dmg`): recipients must right-click → **Open** once (or run `xattr -dr com.apple.quarantine` on the app). This is expected for ad-hoc distribution, not a defect.

The official release path for Gatekeeper-clean distribution is **Developer ID signed and notarized** (`scripts/sign-release.sh`). Notarized releases are currently **deferred** (no Apple Developer Program membership yet). What CI publishes instead: every `v*` tag is built and attached to a **public GitHub pre-release** titled `<tag> (unnotarized test build)`, with ad-hoc signed, non-notarized assets plus an `UNNOTARIZED_TEST_BUILD.txt` marker. Because the build is not notarized, installing it means trusting this repository and the build workflow — macOS cannot verify a publisher identity for you, and this app requests Input Monitoring and Accessibility and can remap input session-wide. Optional DriverKit exclusive-ownership work is deferred ([GitHub issue #2](https://github.com/WXK-AI/razer-viper-control/issues/2)) and is not required for the current remapper.

### Install (zip)

1. Download `RazerMenuBarApp-macOS.zip`, unzip, move **RazerMenuBarApp.app** to **Applications**.
2. Follow the Gatekeeper and permission steps above.

---

## Sign and notarize yourself (no Gatekeeper warning)

You **can** sign the app and DMG locally with an [Apple Developer Program](https://developer.apple.com/programs/) membership ($99/year). This removes the “unidentified developer” warning for you and anyone you distribute the signed build to (after notarization).

```bash
# One-time: install your Developer ID Application certificate in Keychain Access.
# One-time: store notarization credentials in Keychain:
#   xcrun notarytool store-credentials "razer-viper-control-notary" \
#     --apple-id "you@example.com" --team-id "XXXXXXXXXX"

export DEVELOPER_ID="Developer ID Application: Your Name (TEAMID)"
export NOTARY_KEYCHAIN_PROFILE="razer-viper-control-notary"

bash scripts/sign-release.sh
# Rebuilds Release artifacts by default, then signs + notarizes
# build/Release/RazerMenuBarApp-macOS.dmg
#
# Optional: bash scripts/sign-release.sh --reuse-existing-build
# (requires build/Release/BUILD_REVISION to match the current git HEAD)
#
# The script exits safely without building or signing when
# NOTARY_KEYCHAIN_PROFILE is unset. It never accepts a notarization
# password on its command line.
```

The script:

1. Builds a Release `.app` (unless `--reuse-existing-build` and revision metadata match)
2. Signs the app with **Developer ID Application** + hardened runtime
3. Packages the DMG with drag-to-Applications layout
4. Signs the DMG
5. Submits to Apple **notarization** and staples the ticket

Upload that DMG to your own release or share directly — users can drag to Applications and open without right-click workarounds.

Release packaging contracts (DMG path safety, tag/version equality, shellcheck when installed):

```bash
bash scripts/verify-release-contract.sh
```

See [`scripts/sign-release.sh`](scripts/sign-release.sh) for the full flow.

---

## Quick start

1. Plug in the Razer Viper V3 HyperSpeed.
2. Click the menu bar icon for quick profile, DPI stage, and polling switches — or click **Control Center…** (⌘,).
3. In **Performance**, adjust DPI stages (including optional separate X/Y DPI) and polling rate, then click **Apply to Mouse** (⌘⏎).
4. Grant **Input Monitoring** and **Accessibility** under **Diagnostics** when prompted.
5. In **Buttons** / **Wheel**, click controls directly on the Viper V3 diagram to remap them, then toggle **Enable software remapper** and confirm session arming.
6. Remember: software remapping is **session-wide** — trackpads and other mice can be affected while it is enabled.

---

## Permissions

| Permission | Why it's needed |
|------------|-----------------|
| **Input Monitoring** | Read HID feature reports to apply DPI/polling, run diagnostics, and observe input for remapping |
| **Accessibility** | Install the software button/scroll remapping event tap |

Open **System Settings → Privacy & Security** and allow **RazerMenuBarApp** for both. Remapping cannot start until both are granted.

### Emergency pause

Press **⌃⌥⌘R** to pause the software remapper immediately if a mapping makes the pointer unusable. Resume from the menu bar popover or Control Center after fixing mappings.

---

## Profiles

Stored locally at:

`~/Library/Application Support/RazerMenuBarApp/profiles-1532:00B8.json`

Each profile includes: name, icon & accent color, DPI stages (optional separate X/Y stages), active stage, polling rate, bound app bundle IDs for per-app switching, button mappings, wheel settings, remapper toggle, and auto-reapply flag. Profiles can be exported and imported as validated JSON in **Control Center → Profiles** (imported profiles always disable software remapping until explicitly enabled and armed).

---

## CLI (optional)

```bash
chmod +x RazerProbeCLI
./RazerProbeCLI list
./RazerProbeCLI battery
./RazerProbeCLI integration 1600 500
./RazerProbeCLI wheel-probe
./RazerProbeCLI input-capture 15
```

---

## Build from source

### Core + CLI

```bash
swift build
swift test --disable-sandbox
```

### Menu bar app

```bash
sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
make xcode
make test
make release-dmg    # unsigned release + DMG in build/Release/
```

---

## Project layout

| Path | Purpose |
|------|---------|
| `Sources/RazerCore/` | HID, remapper, profiles, adaptive polling, telemetry, portability |
| `RazerMenuBarApp/` | Menu bar popover, Control Center UI, floating HUD |
| `Sources/RazerProbeCLI/` | CLI probe tool |
| `scripts/` | Release build, DMG packaging, optional signing |
| `design/` | Icon and DMG artwork sources |
| `docs/` | README assets, plans, testing matrices |

---

## Architecture notes

| Layer | Scope |
|-------|--------|
| Hardware DPI / polling / supported wheel firmware settings | Device-specific (`1532:00B8` only) via HID feature reports |
| Software button and scroll remapping | Session-wide `CGEvent` tap — cannot identify which pointing device produced an event |
| DriverKit exclusive ownership | Deferred future enhancement ([issue #2](https://github.com/WXK-AI/razer-viper-control/issues/2)); scaffold only, disabled in normal builds |

Active plan: [`docs/plans/2026-12-07-v2-ux-performance-overhaul.md`](docs/plans/2026-12-07-v2-ux-performance-overhaul.md).

Manual acceptance for the CGEvent remapper (button/drag/scroll/pause/permissions/session-wide scope/diagnostics): [`docs/testing/cgevent-remapper-acceptance.md`](docs/testing/cgevent-remapper-acceptance.md). Reliability / reconnect / status UX physical matrix (Task 19): [`docs/testing/reliability-acceptance.md`](docs/testing/reliability-acceptance.md). DriverKit physical matrix remains in [`docs/testing/driverkit-spike.md`](docs/testing/driverkit-spike.md).

## Scope and limitations

- **Device (hardware):** Razer Viper V3 HyperSpeed (`1532:00B8`) only
- **Software remapping:** session-wide; a trackpad or second mouse may be remapped while the remapper is enabled
- **No** RGB, onboard profile save, or Mac App Store distribution
- **CI builds today:** ad-hoc signed, arm64 only, published as unnotarized GitHub **pre-releases** (optional local path: Developer ID + notarization)
- **Unofficial:** not affiliated with Razer Inc.

---

## Credits

- [OpenRazer](https://github.com/openrazer/openrazer) — device protocol
- [Viper V3 HyperSpeed PR](https://github.com/openrazer/openrazer/pull/2149)

---

## License

[MIT License](LICENSE) — Copyright (c) 2026 WXK-AI.

See [LICENSE](LICENSE) for full terms.
