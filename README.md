<p align="center">
  <img src="docs/icon.png" alt="Razer Viper Control icon" width="128" height="128">
</p>

<h1 align="center">Razer Viper Control</h1>

<p align="center">
  A native macOS menu bar app for the <strong>Razer Viper V3 HyperSpeed</strong> (<code>1532:00B8</code>).<br>
  Configure DPI, polling rate, profiles and software button remapping without Razer Synapse.
</p>

<p align="center">
  macOS 13+ · Apple Silicon (arm64) release builds · Swift 5.9 · MIT License
</p>

> **Disclaimer:** This is a community project. It is not affiliated with or endorsed by Razer Inc. Protocol behavior is based on [OpenRazer](https://github.com/openrazer/openrazer) documentation and implemented as new Swift code using user-space `IOHID` feature reports.

## Contents

- [Features](#features)
- [Download and install](#download-and-install)
- [Quick start](#quick-start)
- [Permissions](#permissions)
- [Software remapper](#software-remapper)
- [Profiles](#profiles)
- [Command-line tool](#command-line-tool)
- [Build from source](#build-from-source)
- [Sign and notarize your own build](#sign-and-notarize-your-own-build)
- [Configuration](#configuration)
- [Project layout](#project-layout)
- [Architecture and scope](#architecture-and-scope)
- [Credits](#credits)
- [License](#license)

## Features

- **Menu bar status**: battery level, charging state, active profile, DPI, polling rate and remapper state.
- **Hardware settings** (written to the mouse, `1532:00B8` only):
  - Up to 5 DPI stages (100 to 30,000 DPI) and the active stage.
  - Polling rate: 125, 500 or 1000 Hz.
  - Scroll wheel mode (tactile or free spin), acceleration and smart reel, when the device reports support for them.
- **Profiles**: multiple local profiles stored as JSON, quick switching, and optional auto-reapply on launch or reconnect.
- **Software remapping** through a session-wide `CGEvent` tap. Each button can pass through, be disabled, send a mouse button, send a keyboard shortcut, open a URL (http/https), open an app, or cycle DPI stages or profiles. Wheel up and wheel down can be remapped too.
- **Scroll tuning**: software scroll speed (0.25x to 3x), scroll direction, and Shift to scroll horizontally.
- **Safety**: remapping is off by default and must be armed each session, an emergency pause shortcut (**⌃⌥⌘R**), a warning when a mapping leaves no left or right click, and automatic release of held synthetic buttons on pause, stop or permission loss.
- **Diagnostics**: permission status and shortcuts to System Settings, an opt-in memory-only input capture, a wheel capability probe, and restore of quarantined profile files.
- **Launch at login** (optional).
- **`RazerProbeCLI`**: a command-line tool for probing the device and running hardware round-trip tests.

## Download and install

Download the latest build from **[GitHub Releases](https://github.com/WXK-AI/razer-viper-control/releases)**.

> **Every published release is an unnotarized pre-release.** Assets are ad-hoc signed and **not notarized by Apple**. They are marked as pre-releases (never served as `latest`), titled `<tag> (unnotarized test build)`, and include an `UNNOTARIZED_TEST_BUILD.txt` marker. Installing one means trusting this repository and its build workflow: macOS cannot verify a publisher identity for you, and the app asks for Input Monitoring and Accessibility and can remap input session-wide.

| Asset | Purpose |
|-------|---------|
| `RazerMenuBarApp-macOS.dmg` | Recommended: drag-and-drop install |
| `RazerMenuBarApp-macOS.zip` | Alternative zip install |
| `RazerProbeCLI-macOS.zip` | Optional command-line diagnostics |
| `SHA256SUMS.txt` | SHA-256 checksums for the release files |
| `UNNOTARIZED_TEST_BUILD.txt` | Marker stating the build is not notarized |

To check a download, compare its checksum with the matching line in `SHA256SUMS.txt`:

```bash
shasum -a 256 RazerMenuBarApp-macOS.dmg
```

### Install from the DMG

1. Open `RazerMenuBarApp-macOS.dmg`.
2. Drag **RazerMenuBarApp** onto the **Applications** shortcut.
3. Eject the disk image.
4. Launch **RazerMenuBarApp** from Applications. It runs in the menu bar and has no Dock icon.
5. Grant permissions as described in [Permissions](#permissions).

### Install from the zip

1. Unzip `RazerMenuBarApp-macOS.zip`.
2. Move **RazerMenuBarApp.app** to **Applications**.
3. Follow the first-launch steps below.

### First launch and Gatekeeper

Because release builds are ad-hoc signed and not notarized, macOS may block the first launch.

- **macOS 15 or later:** open the app once, dismiss the warning, then go to **System Settings → Privacy & Security** and click **Open Anyway**.
- **macOS 13 and 14:** do the same, or right-click the app, choose **Open**, then **Open** again.

After the first successful launch, the app opens normally. The same applies to a self-built DMG from `make release-dmg`: recipients need to allow it once in the same way, or run `xattr -dr com.apple.quarantine` on the app.

A Gatekeeper-clean build requires Developer ID signing and notarization, which this project has not set up yet (no Apple Developer Program membership). You can do it yourself; see [Sign and notarize your own build](#sign-and-notarize-your-own-build).

## Quick start

1. Connect the Razer Viper V3 HyperSpeed.
2. Click the mouse icon in the menu bar and choose **Settings…** (⌘,).
3. On the **Profile** tab, set your DPI stages and polling rate, then click **Apply Now**. **Apply Profile** in the menu bar does the same. Hardware commands are only sent to `1532:00B8`.
4. Grant **Input Monitoring** and **Accessibility** (the **Diagnostics** tab has shortcuts to both panes).
5. Optionally, configure remaps on the **Buttons** and **Wheel** tabs, then turn on **Enable software remapper** on the **Profile** tab and confirm **Arm Remapper**.

Hardware changes are saved locally as you edit, but are only written to the mouse when you apply, switch profiles, cycle DPI with a mapped button, or reconnect with auto-reapply turned on. Settings shows **Hardware changes pending** until they are applied.

## Permissions

| Permission | Why it is needed |
|------------|------------------|
| **Input Monitoring** | Access the mouse's HID feature reports, run diagnostic input capture, and observe input for the software remapper. |
| **Accessibility** | Install the remapping event tap and post remapped events. |

In Settings, use the **Input Monitoring** and **Accessibility** buttons on the **Diagnostics** tab. The app asks macOS for access and opens the matching pane in **System Settings → Privacy & Security**, where you enable **RazerMenuBarApp**. If the app is not listed, add it with the **+** button. The remapper cannot be enabled until both permissions are granted. If either permission is revoked while the remapper is running, it stops, releases any held buttons and must be armed again.

## Software remapper

- **Session-wide.** The remapper uses a `CGEvent` tap, which cannot tell which pointing device produced an event. While it is active, your trackpad and any other mouse are remapped too.
- **Off by default, armed per session.** Turning on **Enable software remapper** asks for confirmation (**Arm Remapper**). Arming is never saved: after each launch, the remapper stays idle until you arm it again.
- **Emergency pause.** Press **⌃⌥⌘R** at any time to pause the remapper immediately, for example if a mapping makes the pointer unusable. Pressing it again keeps the remapper paused; resume with **Resume Remapper** in the menu bar once your mappings are fixed.
- **Recovery.** If macOS repeatedly disables the event tap, the remapper pauses itself for safety and must be armed again.

## Profiles

Profiles are stored per device at:

```
~/Library/Application Support/RazerMenuBarApp/profiles-1532:00B8.json
```

Each profile stores a name, DPI stages, active stage, polling rate, button mappings, wheel settings, the remapper preference and the auto-reapply flag.

- The file is written as an owner-only regular file and is limited to 1 MiB and 50 profiles with names of up to 256 bytes.
- On load, the file is validated (symlinks, ownership, size, DPI and polling ranges, shortcuts, URLs and app paths). An unreadable or invalid file is moved aside as a quarantined copy and defaults are loaded.
- Quarantined copies are listed under **Diagnostics → Quarantined profiles**, where you can restore (after re-validation) or reveal them in Finder.

## Command-line tool

`RazerProbeCLI` is included in `RazerProbeCLI-macOS.zip` and can also be run from source with `swift run RazerProbeCLI <command>`.

```bash
chmod +x RazerProbeCLI
./RazerProbeCLI list
./RazerProbeCLI battery
./RazerProbeCLI integration 1600 500
./RazerProbeCLI input-capture 15
```

| Command | What it does |
|---------|--------------|
| `help` (or no command) | Print usage. |
| `list` | List the Razer HID interfaces for `1532:00B8` and the control-interface candidate. |
| `battery` | Print the battery level. |
| `charging` | Print whether the mouse is charging. |
| `dpi` | Print the current DPI (X x Y). |
| `stages` | Print the active stage and all DPI stages. |
| `polling` | Print the polling rate. |
| `wheel` | Print hardware wheel capability and current wheel settings. |
| `wheel-probe` | Probe wheel commands, temporarily change each supported wheel setting, then restore the originals. |
| `input-capture [seconds]` | Capture mouse and scroll events for the given time (default 15 s). Requires Input Monitoring. |
| `integration [temporaryDPI] [temporaryPollingHz]` | Write a temporary DPI and polling rate (defaults 1600 and 500), verify them, then restore and verify the original values. |

`integration` and `wheel-probe` write to the mouse. Both restore the original settings and report an error if restoration cannot be verified. Invalid arguments exit with status 64; runtime errors exit with status 1.

## Build from source

### Requirements

| Component | Needs |
|-----------|-------|
| `RazerCore` library and `RazerProbeCLI` | macOS 13+ and a Swift 5.9+ toolchain (Command Line Tools are enough) |
| Tests | Full **Xcode**, which provides XCTest |
| Menu bar app | Full **Xcode** (not only Command Line Tools) and **[XcodeGen](https://github.com/yonaskolb/XcodeGen) 2.45.4** |
| Regenerating the app icon (optional) | ImageMagick (`magick`) |

`scripts/generate-xcodeproj.sh` refuses to run with any XcodeGen version other than 2.45.4. To use a different installed version on purpose, set `XCODEGEN_VERSION` to that version.

### Core library and CLI

```bash
swift build
swift test --disable-sandbox
swift run RazerProbeCLI list
```

### Menu bar app

```bash
sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
make xcode        # generate the Xcode project and build the Debug app
make xcode-run    # build, then open build/DerivedData/Build/Products/Debug/RazerMenuBarApp.app
make release-dmg  # ad-hoc signed Release build + DMG in build/Release/
```

`make release-dmg` requires a clean git worktree. It builds the app and CLI for `arm64` (override with `RELEASE_ARCH`), runs the tests and writes the artifacts to `build/Release/`.

### Make targets

| Target | What it runs |
|--------|--------------|
| `make build` | `swift build` |
| `make test` | `swift test` (checks for a full Xcode install first) |
| `make cli-list` | `swift run RazerProbeCLI list` |
| `make cli-integration` | `swift run RazerProbeCLI integration 1600 500` |
| `make xcode` | `scripts/xcode-build.sh` (XcodeGen + Debug `xcodebuild`) |
| `make xcode-run` | `make xcode`, then open the Debug app |
| `make release-dmg` | `scripts/ci-release-build.sh` and `scripts/package-dmg.sh` |
| `make sign-release` | `scripts/sign-release.sh` |
| `make verify-release` | `scripts/verify-release-contract.sh` |

## Sign and notarize your own build

With an [Apple Developer Program](https://developer.apple.com/programs/) membership, you can produce a Developer ID signed and notarized DMG that opens without Gatekeeper warnings.

```bash
# One-time: install your Developer ID Application certificate in Keychain Access.
# One-time: store notarization credentials in the Keychain:
#   xcrun notarytool store-credentials "razer-viper-control-notary" \
#     --apple-id "you@example.com" --team-id "XXXXXXXXXX"

export DEVELOPER_ID="Developer ID Application: Your Name (TEAMID)"
export NOTARY_KEYCHAIN_PROFILE="razer-viper-control-notary"

bash scripts/sign-release.sh
```

The script:

1. Builds the Release app and CLI (unless you pass `--reuse-existing-build`, which requires `build/Release/BUILD_REVISION` to match the current git `HEAD` and a clean worktree).
2. Signs the app with your Developer ID and the hardened runtime.
3. Submits the app for notarization and staples its ticket.
4. Packages the drag-to-Applications DMG (without the unnotarized marker) and signs it.
5. Submits the DMG for notarization, staples its ticket and runs Gatekeeper checks.

If `NOTARY_KEYCHAIN_PROFILE` is not set, the script exits without building or signing anything. It never takes a notarization password on the command line.

### Release workflow (maintainers)

Pushing a tag of the form `vMAJOR.MINOR.PATCH` that matches `MARKETING_VERSION` in `project.yml` runs `.github/workflows/release.yml`. It builds the app and CLI, verifies the release contract and publishes an unnotarized GitHub pre-release. The workflow never creates tags and refuses to overwrite an existing release that it did not publish.

To check the release packaging contracts locally (shell syntax, tag/version rules, workflow checks, and ShellCheck when installed):

```bash
bash scripts/verify-release-contract.sh
```

## Configuration

The app has no runtime environment variables; all settings live in the profile file and the Settings window. The build and release scripts read these variables:

| Variable | Used by | Purpose |
|----------|---------|---------|
| `DEVELOPER_ID` | `scripts/sign-release.sh` | Developer ID Application signing identity (required for signing). |
| `NOTARY_KEYCHAIN_PROFILE` | `scripts/sign-release.sh` | `notarytool` Keychain profile name. If unset, signing is skipped. |
| `RELEASE_ARCH` | Release build, signing and contract scripts | Target architecture (default `arm64`). |
| `XCODEGEN_VERSION` | `scripts/generate-xcodeproj.sh` | Required XcodeGen version (default `2.45.4`). |
| `DEVELOPER_DIR` | `scripts/xcode-build.sh` | Xcode developer directory (otherwise `xcode-select -p`, then `/Applications/Xcode.app`). |
| `RELEASE_TAG` | `scripts/verify-release-contract.sh` | Release tag to check against `MARKETING_VERSION`. |
| `VERIFY_RELEASE_ARTIFACTS` | `scripts/verify-release-contract.sh` | Set to `1` to also check the built artifacts in `build/Release/`. |

## Project layout

| Path | Contents |
|------|----------|
| `Sources/RazerCore/` | HID protocol, device session, hardware apply, remapper, profiles and validation |
| `Sources/RazerProbeCLI/` | `RazerProbeCLI` command-line tool |
| `RazerMenuBarApp/` | Menu bar app and Settings UI (SwiftUI) |
| `RazerHIDDriver/` | DriverKit extension scaffold (deferred; not embedded in normal builds) |
| `Tests/` | `RazerCoreTests` and `RazerProbeCLITests` |
| `scripts/` | Xcode project generation, release build, DMG packaging, signing and release-contract checks |
| `design/` | Icon and DMG background artwork |
| `docs/` | README assets, plans and manual test matrices |
| `Package.swift`, `project.yml` | Swift package and XcodeGen project definitions |

## Architecture and scope

| Layer | Scope |
|-------|-------|
| DPI, polling rate and supported wheel firmware settings | Device-specific (`1532:00B8` only), via HID feature reports |
| Software button and scroll remapping | Session-wide `CGEvent` tap; cannot identify which pointing device produced an event |
| DriverKit exclusive ownership | Deferred future work ([issue #2](https://github.com/WXK-AI/razer-viper-control/issues/2)); scaffold only, disabled in normal builds and not required by the current remapper |

Limitations:

- Hardware control supports only the Razer Viper V3 HyperSpeed (`1532:00B8`).
- No RGB control, no saving to onboard profiles, no Mac App Store distribution.
- Published builds are ad-hoc signed, arm64 only, and not notarized.

Further reading:

- Active plan: [`docs/plans/2026-07-18-reliability-and-status-ux-improvements.md`](docs/plans/2026-07-18-reliability-and-status-ux-improvements.md)
- Remapper acceptance checklist: [`docs/testing/cgevent-remapper-acceptance.md`](docs/testing/cgevent-remapper-acceptance.md)
- Reliability, reconnect and status UX matrix: [`docs/testing/reliability-acceptance.md`](docs/testing/reliability-acceptance.md)
- DriverKit spike matrix: [`docs/testing/driverkit-spike.md`](docs/testing/driverkit-spike.md), with entitlement notes in [`docs/driverkit-entitlements.md`](docs/driverkit-entitlements.md)

## Credits

- [OpenRazer](https://github.com/openrazer/openrazer) for the device protocol documentation
- [OpenRazer pull request #2149](https://github.com/openrazer/openrazer/pull/2149) for the Viper V3 HyperSpeed

## License

Released under the [MIT License](LICENSE). Copyright (c) 2026 WXK-AI.
