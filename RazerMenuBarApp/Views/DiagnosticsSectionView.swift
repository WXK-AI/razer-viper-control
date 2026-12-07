import RazerCore
import SwiftUI

struct DiagnosticsSectionView: View {
    @ObservedObject var model: AppModel
    @State private var captureFilter: CaptureFilter = .all

    private enum CaptureFilter: String, CaseIterable, Identifiable {
        case all = "All"
        case remapped = "Remapped"
        case consumed = "Consumed"
        case passthrough = "Passthrough"
        case observed = "Observed"

        var id: String { rawValue }
    }

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    private var filteredEntries: [InputCaptureSession.Entry] {
        let reversed = model.captureEntries.reversed()
        switch captureFilter {
        case .all:
            return Array(reversed)
        case .remapped:
            return reversed.filter { $0.disposition == .remapped }
        case .consumed:
            return reversed.filter { $0.disposition == .consumed }
        case .passthrough:
            return reversed.filter { $0.disposition == .passthrough }
        case .observed:
            return reversed.filter { $0.disposition == .observed }
        }
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                preferencesCard
                permissionsCard
                telemetryAndProbeCard
                inputCaptureCard
                quarantineCard
                developerDisclosureCard
            }
            .padding(20)
        }
        .onAppear {
            model.refreshPermissions()
            model.refreshQuarantineList()
            model.probeWheelHardware()
        }
    }

    private var preferencesCard: some View {
        SurfaceCard {
            Text("App Preferences")
                .font(.headline)

            Picker("Menu bar display", selection: $model.menuBarDisplayMode) {
                ForEach(MenuBarDisplayMode.allCases) { mode in
                    Text("\(mode.displayName) (\(mode.examplePreview))").tag(mode)
                }
            }

            HStack {
                Toggle("Show floating on-screen HUD for DPI & profile changes", isOn: $model.hudEnabled)
                Spacer()
                Button("Preview HUD") {
                    model.previewHUD()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            Toggle("Auto-switch profiles by active application", isOn: $model.autoSwitchByApp)

            Toggle(
                "Launch at login",
                isOn: Binding(
                    get: { model.launchAtLogin },
                    set: { model.setLaunchAtLogin($0) }
                )
            )
        }
    }

    private var permissionsCard: some View {
        SurfaceCard {
            HStack {
                Text("Permissions Readiness")
                    .font(.headline)
                Spacer()
                Button("Refresh") {
                    model.refreshPermissions()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            permissionRow(
                title: "Input Monitoring",
                detail: "Reads Razer HID feature reports and observes mouse input.",
                granted: model.permissions.inputMonitoringGranted
            ) {
                model.openInputMonitoringSettings()
            }

            permissionRow(
                title: "Accessibility",
                detail: "Installs the global CGEvent tap for button and wheel remapping.",
                granted: model.permissions.accessibilityGranted
            ) {
                model.openAccessibilitySettings()
            }
        }
    }

    private func permissionRow(
        title: String,
        detail: String,
        granted: Bool,
        openSettings: @escaping () -> Void
    ) -> some View {
        HStack(spacing: 10) {
            Image(systemName: granted ? "checkmark.circle.fill" : "exclamationmark.triangle.fill")
                .foregroundStyle(granted ? ProfileAccentColor.emerald.color : .orange)
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.subheadline.weight(.semibold))
                Text(detail)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Spacer()
            StatusPill(title: granted ? "Granted" : "Missing", color: granted ? ProfileAccentColor.emerald.color : .orange)
            Button("Open Settings") {
                openSettings()
            }
            .buttonStyle(.bordered)
            .controlSize(.small)
        }
    }

    private var telemetryAndProbeCard: some View {
        SurfaceCard {
            HStack {
                Text("Telemetry & Hardware Probe")
                    .font(.headline)
                Spacer()
                Button("Probe Wheel Commands") {
                    model.probeWheelHardware()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            HStack(spacing: 16) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Polling Cadence")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text(AdaptivePollPolicy.cadenceDescription(interval: model.currentPollInterval))
                        .font(.callout.weight(.medium))
                }
                VStack(alignment: .leading, spacing: 2) {
                    Text("Removal Monitor")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text(removalMonitorDescription)
                        .font(.callout.weight(.medium))
                }
            }

            BatterySparklineView(samples: model.batteryHistory, accent: accentColor)

            Text(model.wheelProbeSummary)
                .font(.system(.caption, design: .monospaced))
                .foregroundStyle(.secondary)
                .textSelection(.enabled)
        }
    }

    private var removalMonitorDescription: String {
        switch model.removalMonitoringStatus {
        case .active:
            return "Event-driven (IOHIDManager)"
        case .degradedNoStableIdentity:
            return "5s fallback (no registry ID)"
        case let .unavailable(reason):
            return "Unavailable (\(reason))"
        }
    }

    private var inputCaptureCard: some View {
        SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Live Input Capture (Opt-In, Memory-Only)")
                        .font(.headline)
                    Text("Logs event type, button, wheel axes, and remap disposition in memory only. Keyboard characters are never recorded.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Toggle(
                    "Capture",
                    isOn: Binding(
                        get: { model.diagnosticsCaptureEnabled },
                        set: { model.setDiagnosticsCaptureEnabled($0) }
                    )
                )
                .toggleStyle(.switch)
            }

            HStack {
                Picker("Filter", selection: $captureFilter) {
                    ForEach(CaptureFilter.allCases) { filter in
                        Text(filter.rawValue).tag(filter)
                    }
                }
                .pickerStyle(.segmented)

                Spacer()

                Text("\(filteredEntries.count) shown")
                    .font(.caption.monospacedDigit())
                    .foregroundStyle(.secondary)

                Button("Clear") {
                    model.clearDiagnosticsCapture()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
                .disabled(model.captureEntries.isEmpty)
            }

            if filteredEntries.isEmpty {
                Text(model.diagnosticsCaptureEnabled ? "Listening for mouse button or scroll events…" : "Enable capture to inspect live remapper events.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .padding(.vertical, 8)
            } else {
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 6) {
                        ForEach(filteredEntries) { entry in
                            VStack(alignment: .leading, spacing: 2) {
                                Text(entry.summary)
                                    .font(.system(.caption, design: .monospaced))
                                HStack(spacing: 8) {
                                    Text(entry.eventType)
                                    Text(entry.disposition.displayName)
                                    if entry.isSynthetic {
                                        Text("synthetic")
                                    }
                                    if let button = entry.buttonNumber {
                                        Text("btn \(button)")
                                    }
                                    if let control = entry.control {
                                        Text(control.displayName)
                                    }
                                }
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                                if let axes = entry.wheelAxes {
                                    Text(axes.summary)
                                        .font(.system(.caption2, design: .monospaced))
                                        .foregroundStyle(.secondary)
                                }
                            }
                            .padding(6)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(RoundedRectangle(cornerRadius: 6, style: .continuous).fill(Color.primary.opacity(0.04)))
                        }
                    }
                }
                .frame(minHeight: 160, maxHeight: 220)
            }
        }
    }

    private var quarantineCard: some View {
        SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Quarantined Profiles")
                        .font(.headline)
                    Text("Previously unreadable profile files. Restore re-validates a file before replacing active profiles.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Button("Refresh List") {
                    model.refreshQuarantineList()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            if model.quarantinedArtifacts.isEmpty {
                Text("No quarantine artifacts.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(model.quarantinedArtifacts, id: \.path) { url in
                    HStack(spacing: 8) {
                        Text(url.lastPathComponent)
                            .font(.system(.caption, design: .monospaced))
                            .lineLimit(2)
                        Spacer()
                        Button("Restore") {
                            model.restoreQuarantinedProfile(from: url)
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)
                        Button("Reveal in Finder") {
                            model.revealInFinder(url)
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)
                    }
                }
            }
        }
    }

    private var developerDisclosureCard: some View {
        SurfaceCard {
            DisclosureGroup("Advanced & Developer (DriverKit Spike)", isExpanded: $model.showDeveloperDiagnostics) {
                VStack(alignment: .leading, spacing: 8) {
                    Text(model.driverStatusMessage)
                        .font(.callout)
                    Text("State: \(model.driverActivationState.displayName)")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    if let error = model.driverLastError {
                        Text(error)
                            .font(.caption)
                            .foregroundStyle(.orange)
                    }
                    Text("Physical acceptance checklist: docs/testing/driverkit-spike.md")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                    HStack {
                        Button("Activate Driver") { model.activateDriverExtension() }
                            .buttonStyle(.bordered)
                        Button("Deactivate Driver") { model.deactivateDriverExtension() }
                            .buttonStyle(.bordered)
                    }
                }
                .padding(.top, 8)
            }
        }
    }
}
