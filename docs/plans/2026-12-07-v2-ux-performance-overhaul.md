# Plan: Razer Viper Control v2 UX, Architecture & Efficiency Overhaul

## Goal

Elevate **Razer Viper Control** into a best-in-class native macOS mouse companion utility across runtime efficiency, hardware/software power features, and Apple HIG-aligned interface polish — without sacrificing any existing HID safety, remapper recovery, or release-packaging guarantees.

User-visible outcomes:
- Rich **Quick-Control Menu Bar Popover** (inline profile switcher, one-click DPI stage switching, polling rate toggle, live battery bar, remapper status/pause, and inline persistence recovery).
- **Control Center Window** (`NavigationSplitView` sidebar + toolbar + Overview, Performance, Buttons, Wheel, Profiles, Diagnostics) with an interactive top-down **Razer Viper V3 HyperSpeed** button map, inline shortcut recorder + macOS presets, and **Independent X/Y DPI** controls + visual DPI stage bar chart.
- **Per-App Auto-Profile Switching** (`NSWorkspace.didActivateApplicationNotification`) that switches profiles when bound apps gain focus and reverts to the user's base profile otherwise.
- **Floating On-Screen HUD** (non-activating borderless `NSPanel`) for DPI cycling, profile switching, auto-app switching, and emergency pause (`⌃⌥⌘R`).
- **Adaptive HID Polling** (`5s` active when UI open or removal monitoring degraded → `30s` power-saving idle with active event-driven removal detection) plus bounded **Battery History & Drain Rate Telemetry**.
- **Profile Presets, Duplication, Appearance Customization, and JSON Import/Export** (validated fail-closed with `remapperEnabled = false` on imported profiles).

## Current Codebase Facts

- `Sources/RazerCore/`: 26 Swift modules implementing OpenRazer 90-byte HID feature reports (`RazerReport.swift`), bounded polling & BUSY retries (`RazerCommandClient.swift`), deterministic USB-over-BT interface selection (`HIDDeviceDiscovery.swift`), event-driven IOHIDManager removal & sleep/wake recovery (`DeviceSession.swift`, `DeviceLifecycleGate.swift`, `DeviceRefreshCoordinator.swift`), post-apply readback verification (`HardwareProfileApplier.swift`), FD-hardened `0600`/`0700` storage & quarantine (`ProfileStore.swift`, `ProfileSafetyValidator.swift`), and fail-closed `CGEvent` button/scroll remapping (`InputRemapper.swift`, `InputRemapperEngine.swift`).
- `RazerMenuBarApp/`: macOS 13.0+ `LSUIElement` SwiftUI/AppKit app (`project.yml`, `MACOSX_DEPLOYMENT_TARGET: "13.0"`, Swift 5.9). Previously used a plain-text `MenuBarExtra` and a fixed `560×680` 4-tab `SettingsView`.
- `Tests/RazerCoreTests/` + `Tests/RazerProbeCLITests/`: 233+ unit tests verified on `macos-15`.
- `scripts/verify-release-contract.sh` + `.github/workflows/ci.yml` + `.github/workflows/release.yml`: strict CI/release contracts requiring SHA-pinned actions, `persist-credentials: false`, top-level permission checks, and verified XcodeGen `2.45.4`.

## Decisions

1. **Runtime Stack — Native Swift 5.9 + SwiftUI + AppKit (`RazerCore`), NOT Rust/GPUI or Go**:
   - Native `LSUIElement` Swift/AppKit/SwiftUI idles at ~25 MB RSS, 0% CPU, and 0 GPU VRAM when closed, whereas GPUI requires a Metal compositor + Cocoa FFI bridge for `MenuBarExtra`/`NSPanel`/`SMAppService` and Go requires CGO/IPC hops across the `IOHIDDevice` and `CGEventTap` hot path.
   - Keeping `RazerCore` preserves 100% of the physically verified HID protocol, `CGEventTap` zero-hop latency, and 233+ existing unit tests.
2. **Data Model Compatibility (`ProfileBundle.currentSchemaVersion == 2`)**:
   - Extend `MouseProfile` purely additively (`dpiStagesY`, `associatedAppBundleIDs`, `iconName`, `accentColorName`) with `decodeIfPresent` defaults and trailing defaulted initializer parameters so v1/v2 bundles and all existing tests remain backward compatible.
3. **Efficiency & Power (`AdaptivePollPolicy` + `BatteryHistoryStore`)**:
   - Reduce background HID wakeups by 6× (`5s` → `30s`) while connected and idle whenever `IOHIDManager` removal monitoring is `.active`, snapping immediately back to `5s` when the popover or Control Center opens or auto-apply is pending.
4. **Safety & Recovery Invariants Preserved**:
   - Session-only `remapperArmed` consent never persists and resets on import (`ProfilePortability` forces `remapperEnabled = false`).
   - `ProfileSafetyValidator` enforces bounds/charsets on `dpiStagesY`, `associatedAppBundleIDs`, `iconName`, and `accentColorName`.
   - Imported bundles never touch disk until validated.
5. **macOS 13.0+ Deployment Target Compatibility**:
   - No macOS 14+ APIs (`@Observable`, `ContentUnavailableView`, `SettingsLink`, `.symbolEffect`, 2-arg `.onChange`, etc.).

## Open Questions

- Physical hardware & visual QA on macOS 13–15 (Light/Dark, Increase Contrast, Reduce Transparency, Reduce Motion, VoiceOver, live Viper V3 HyperSpeed X/Y DPI write + readback verification) must be run on a Mac or via GitHub Actions `macos-15` CI since this environment is Linux x86_64.

## Implementation Steps

- [x] Step 1: Write planning handoff document in `docs/plans/2026-12-07-v2-ux-performance-overhaul.md`
- [x] Step 2: Upgrade `RazerCore` models, X/Y DPI protocol & applier, safety validator, and add `AdaptivePollPolicy`, `BatteryHistoryStore`, `AppProfileSwitchCoordinator`, `ProfilePresets`, `ProfilePortability`, `MenuBarDisplayMode`
- [x] Step 3: Overhaul `RazerMenuBarApp` (`AppPreferences`, `HUDOverlayController`, `AppModel`, `DesignSystem`, `ViperV3DiagramView`, `MenuBarPopoverView`, `ControlCenterView` + all 6 section views, `RazerMenuBarApp.swift`, `SettingsView.swift`)
- [x] Step 4: Add comprehensive `XCTest` unit tests in `Tests/RazerCoreTests/` for all new core modules and X/Y DPI support
- [x] Step 5: Harden `.github/workflows/ci.yml` (`build-app` job with SHA-verified XcodeGen) and update `README.md`
- [x] Step 6 (Linux VM scope): Run `scripts/verify-release-contract.sh` and static/API/compatibility verification across all Swift sources and tests (`swift test --disable-sandbox` and `xcodebuild` deferred to macOS / GitHub Actions `macos-15` CI)

## Files Expected To Change

- `docs/plans/2026-12-07-v2-ux-performance-overhaul.md`
- `Sources/RazerCore/ControlModels.swift`
- `Sources/RazerCore/RazerReport.swift`
- `Sources/RazerCore/RazerCommandClient.swift`
- `Sources/RazerCore/ProfileStore.swift`
- `Sources/RazerCore/ProfileSafetyValidator.swift`
- `Sources/RazerCore/ProfileDraft.swift`
- `Sources/RazerCore/HardwareApplyPolicy.swift`
- `Sources/RazerCore/HardwareProfileApplier.swift`
- `Sources/RazerCore/DeviceSession.swift`
- `Sources/RazerCore/AdaptivePollPolicy.swift` (new)
- `Sources/RazerCore/BatteryHistoryStore.swift` (new)
- `Sources/RazerCore/AppProfileSwitchCoordinator.swift` (new)
- `Sources/RazerCore/ProfilePresets.swift` (new)
- `Sources/RazerCore/ProfilePortability.swift` (new)
- `Sources/RazerCore/MenuBarDisplayMode.swift` (new)
- `RazerMenuBarApp/AppPreferences.swift` (new)
- `RazerMenuBarApp/HUDOverlayController.swift` (new)
- `RazerMenuBarApp/AppModel.swift`
- `RazerMenuBarApp/Components/DesignSystem.swift` (new)
- `RazerMenuBarApp/Components/ViperV3DiagramView.swift` (new)
- `RazerMenuBarApp/Views/MenuBarPopoverView.swift` (new)
- `RazerMenuBarApp/Views/ControlCenterView.swift` (new)
- `RazerMenuBarApp/Views/OverviewSectionView.swift` (new)
- `RazerMenuBarApp/Views/PerformanceSectionView.swift` (new)
- `RazerMenuBarApp/Views/ButtonsSectionView.swift` (new)
- `RazerMenuBarApp/Views/WheelSectionView.swift` (new)
- `RazerMenuBarApp/Views/ProfilesSectionView.swift` (new)
- `RazerMenuBarApp/Views/DiagnosticsSectionView.swift` (new)
- `RazerMenuBarApp/RazerMenuBarApp.swift`
- `RazerMenuBarApp/SettingsView.swift`
- `Tests/RazerCoreTests/ControlModelsTests.swift`
- `Tests/RazerCoreTests/AdaptivePollPolicyTests.swift` (new)
- `Tests/RazerCoreTests/BatteryHistoryStoreTests.swift` (new)
- `Tests/RazerCoreTests/AppProfileSwitchCoordinatorTests.swift` (new)
- `Tests/RazerCoreTests/ProfilePortabilityTests.swift` (new)
- `Tests/RazerCoreTests/MenuBarDisplayModeTests.swift` (new)
- `Tests/RazerCoreTests/IndependentXYDPITests.swift` (new)
- `.github/workflows/ci.yml`
- `README.md`

## Tests And Verification

```bash
bash scripts/verify-release-contract.sh
swift test --disable-sandbox
make xcode
xcodebuild -scheme RazerMenuBarApp -configuration Debug -derivedDataPath build/ReviewDerivedData build
```

## Cursor Handoff Prompt

```text
Implement this plan: docs/plans/2026-12-07-v2-ux-performance-overhaul.md

Follow the checklist in order. Keep the plan updated as you complete items. Do not expand scope without asking. Preserve unrelated user changes. Run the verification commands listed in the plan and report the results.
```
