import RazerCore
import SwiftUI

struct OverviewSectionView: View {
    @ObservedObject var model: AppModel
    let onSelectDestination: (ControlCenterDestination) -> Void

    private static let timeFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.dateStyle = .none
        formatter.timeStyle = .short
        return formatter
    }()

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                heroCard
                hardwareSyncCard
                if !model.permissions.remapperReady {
                    permissionsCard
                }
                quickActionsGrid
            }
            .padding(20)
        }
    }

    private var heroCard: some View {
        SurfaceCard(accentBorder: model.isConnected ? accentColor.opacity(0.32) : nil) {
            HStack(alignment: .top, spacing: 14) {
                ZStack {
                    RoundedRectangle(cornerRadius: 12, style: .continuous)
                        .fill(model.isConnected ? accentColor.opacity(0.15) : Color.secondary.opacity(0.12))
                        .frame(width: 48, height: 48)
                    Image(systemName: model.isConnected ? "computermouse.fill" : "computermouse")
                        .font(.title2.weight(.semibold))
                        .foregroundStyle(model.isConnected ? accentColor : .secondary)
                }

                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 8) {
                        Text(DeviceDescriptor.productName)
                            .font(.title3.bold())
                        StatusPill(
                            title: model.isConnected ? "Connected" : model.statusMessage,
                            color: model.isConnected ? accentColor : .orange
                        )
                    }
                    HStack(spacing: 10) {
                        Label(model.profileName, systemImage: model.selectedProfile?.resolvedIconName ?? "computermouse.fill")
                            .font(.callout)
                            .foregroundStyle(.secondary)
                        if let autoApp = model.autoSwitchedAppName, !autoApp.isEmpty {
                            StatusPill(title: "Auto • \(autoApp)", color: accentColor, systemImage: "app.badge")
                        }
                    }
                }

                Spacer()

                if model.isConnected {
                    BatteryBarView(
                        percent: model.batteryPercent,
                        isCharging: model.isCharging,
                        isLow: model.menuStatus.statusItemIsLowBattery
                    )
                }
            }

            Divider()

            HStack(spacing: 16) {
                metricTile(
                    title: "Active DPI",
                    value: model.activeDPI == model.activeDPIY || model.activeDPIY == 0
                        ? "\(model.activeDPI)"
                        : "\(model.activeDPI) × \(model.activeDPIY)",
                    subtitle: "Stage \(model.selectedProfile?.activeStage ?? 1) of \(model.selectedProfile?.dpiStages.count ?? 1)"
                )
                metricTile(
                    title: "Polling Rate",
                    value: model.pollingRateHz.map { "\($0) Hz" } ?? "Unknown",
                    subtitle: pollingLatencyDescription(model.pollingRateHz)
                )
                metricTile(
                    title: "Remapper",
                    value: model.remapperStatus.title,
                    subtitle: model.remapperArmed ? "Armed for session" : "Not armed"
                )
                metricTile(
                    title: "Poll Cadence",
                    value: "\(Int(model.currentPollInterval))s",
                    subtitle: AdaptivePollPolicy.cadenceDescription(interval: model.currentPollInterval)
                )
            }

            if !model.batteryHistory.isEmpty {
                Divider()
                HStack {
                    Text("Battery Telemetry")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                    Spacer()
                    if let drain = model.estimatedBatteryDrainPerHour {
                        Text(String(format: "Est. %.1f%%/hr drain", drain))
                            .font(.caption.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                }
                BatterySparklineView(samples: model.batteryHistory, accent: accentColor)
            }
        }
    }

    private func metricTile(title: String, value: String, subtitle: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title)
                .font(.caption)
                .foregroundStyle(.secondary)
            Text(value)
                .font(.headline.monospacedDigit())
                .lineLimit(1)
            Text(subtitle)
                .font(.caption2)
                .foregroundStyle(.secondary)
                .lineLimit(1)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func pollingLatencyDescription(_ hz: Int?) -> String {
        switch hz {
        case 1000: return "1.0 ms interval"
        case 500: return "2.0 ms interval"
        case 125: return "8.0 ms interval"
        default: return "Waiting for readback"
        }
    }

    private var hardwareSyncCard: some View {
        let pending = model.pendingHardwareFields
        return SurfaceCard(accentBorder: pending.isEmpty ? nil : Color.orange.opacity(0.35)) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 8) {
                        Image(systemName: pending.isEmpty ? "checkmark.seal.fill" : "arrow.triangle.2.circlepath.circle.fill")
                            .foregroundStyle(pending.isEmpty ? ProfileAccentColor.emerald.color : .orange)
                        Text(pending.isEmpty ? "Mouse hardware matches active profile" : "Pending hardware changes")
                            .font(.headline)
                    }
                    if pending.isEmpty {
                        if let lastApply = model.lastHardwareApplyDate {
                            Text("Last verified at \(Self.timeFormatter.string(from: lastApply))")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        } else {
                            Text("Readback verified when connected or applied.")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    } else {
                        Text("Modified locally: \(pending.map(\.displayName).joined(separator: ", "))")
                            .font(.caption)
                            .foregroundStyle(.orange)
                    }
                }
                Spacer()
                if !pending.isEmpty {
                    Button("Apply to Mouse") {
                        model.applySelectedProfile(reason: .explicitApply)
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(accentColor)
                    .disabled(!(model.profileDraft?.isValid ?? false) || !model.isConnected)
                }
            }
        }
    }

    private var permissionsCard: some View {
        SurfaceCard(accentBorder: Color.orange.opacity(0.35)) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Label("Permissions needed for full control", systemImage: "lock.shield")
                        .font(.headline)
                        .foregroundStyle(.orange)
                    Text(model.permissions.summary)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                HStack(spacing: 8) {
                    if !model.permissions.inputMonitoringGranted {
                        Button("Input Monitoring") { model.openInputMonitoringSettings() }
                    }
                    if !model.permissions.accessibilityGranted {
                        Button("Accessibility") { model.openAccessibilitySettings() }
                    }
                    Button("Refresh") { model.refreshPermissions() }
                }
            }
        }
    }

    private var quickActionsGrid: some View {
        HStack(spacing: 12) {
            quickActionTile(
                title: "Tune DPI & Polling",
                subtitle: "Adjust stages, X/Y DPI, and Hz",
                systemImage: "speedometer",
                destination: .performance
            )
            quickActionTile(
                title: "Visual Button Map",
                subtitle: "Remap clicks, side buttons, shortcuts",
                systemImage: "computermouse",
                destination: .buttons
            )
            quickActionTile(
                title: "Profiles & Auto-Switch",
                subtitle: "Presets, per-app rules, import/export",
                systemImage: "square.stack.3d.up",
                destination: .profiles
            )
        }
    }

    private func quickActionTile(
        title: String,
        subtitle: String,
        systemImage: String,
        destination: ControlCenterDestination
    ) -> some View {
        Button {
            onSelectDestination(destination)
        } label: {
            SurfaceCard {
                Image(systemName: systemImage)
                    .font(.title3)
                    .foregroundStyle(accentColor)
                Text(title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.primary)
                Text(subtitle)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .buttonStyle(.plain)
    }
}
