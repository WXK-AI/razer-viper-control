import AppKit
import RazerCore
import SwiftUI

struct MenuBarPopoverView: View {
    @ObservedObject var model: AppModel
    let openControlCenter: () -> Void
    @State private var showSaveFailureRecovery = false

    private var status: MenuStatusPresentation {
        model.menuStatus
    }

    private var activeProfile: MouseProfile? {
        model.selectedProfile
    }

    private var accentColor: Color {
        activeProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            headerSection
            warningsAndStatusSection
            profileSection
            dpiStageSection
            pollingRateSection

            if status.remapperTitle != nil {
                remapperSection
            }

            if showSaveFailureRecovery {
                saveFailureRecoverySection
            }

            Divider()
            footerSection
        }
        .padding(14)
        .frame(width: 332)
        .onAppear {
            model.setPopoverVisible(true)
        }
        .onDisappear {
            model.setPopoverVisible(false)
            showSaveFailureRecovery = false
        }
    }

    private var headerSection: some View {
        HStack(alignment: .center, spacing: 10) {
            ZStack {
                RoundedRectangle(cornerRadius: 9, style: .continuous)
                    .fill(status.isConnected ? accentColor.opacity(0.16) : Color.secondary.opacity(0.12))
                    .frame(width: 34, height: 34)
                Image(systemName: status.isConnected ? "computermouse.fill" : "computermouse")
                    .font(.system(size: 16, weight: .semibold))
                    .foregroundStyle(status.isConnected ? accentColor : .secondary)
            }

            VStack(alignment: .leading, spacing: 2) {
                Text(DeviceDescriptor.productName)
                    .font(.headline)
                    .lineLimit(1)
                HStack(spacing: 6) {
                    StatusPill(
                        title: status.isConnected ? "Connected" : status.connectionLine,
                        color: status.isConnected ? accentColor : .secondary
                    )
                    if status.isConnected {
                        Text(model.activeDPI == model.activeDPIY || model.activeDPIY == 0
                             ? "\(model.activeDPI) DPI"
                             : "\(model.activeDPI)×\(model.activeDPIY)")
                            .font(.caption.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                }
            }

            Spacer(minLength: 4)

            if let battery = status.battery {
                BatteryBarView(
                    percent: battery.percent,
                    isCharging: battery.isCharging,
                    isLow: battery.isLow
                )
            }
        }
    }

    @ViewBuilder
    private var warningsAndStatusSection: some View {
        let hasDetail = status.isConnected && status.connectedDetailLine != nil
        let hasTransient = status.transientLine != nil
        let hasWarnings = !status.warningLines.isEmpty

        if hasDetail || hasTransient || hasWarnings {
            VStack(alignment: .leading, spacing: 5) {
                if let transient = status.transientLine {
                    Label(transient, systemImage: "arrow.triangle.2.circlepath")
                        .font(.caption)
                        .foregroundStyle(accentColor)
                }
                if status.isConnected, let detail = status.connectedDetailLine {
                    Label(detail, systemImage: "info.circle")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                ForEach(Array(status.warningLines.enumerated()), id: \.offset) { _, warning in
                    Text(warning)
                        .font(.caption)
                        .foregroundStyle(.orange)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .padding(8)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(hasWarnings ? Color.orange.opacity(0.10) : Color.primary.opacity(0.05))
            )
        }
    }

    private var profileSection: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text("Profile")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                Spacer()
                if let autoApp = model.autoSwitchedAppName, !autoApp.isEmpty {
                    StatusPill(title: "Auto • \(autoApp)", color: accentColor, systemImage: "app.badge")
                }
            }

            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 6) {
                    ForEach(model.bundle.profiles) { profile in
                        let selected = profile.id == model.bundle.selectedProfileID
                        let chipColor = profile.resolvedAccentColor.color
                        Button {
                            model.selectProfile(profile)
                        } label: {
                            HStack(spacing: 5) {
                                Image(systemName: profile.resolvedIconName)
                                    .font(.caption2)
                                Text(profile.name)
                                    .font(.caption.weight(selected ? .semibold : .regular))
                                    .lineLimit(1)
                            }
                            .padding(.horizontal, 9)
                            .padding(.vertical, 5)
                            .foregroundStyle(selected ? Color.white : Color.primary)
                            .background(
                                Capsule()
                                    .fill(selected ? chipColor : Color.primary.opacity(0.07))
                            )
                            .overlay(
                                Capsule()
                                    .strokeBorder(selected ? chipColor : Color.primary.opacity(0.10), lineWidth: 0.75)
                            )
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
        }
    }

    private var dpiStageSection: some View {
        let stages = activeProfile?.dpiStages ?? []
        let activeStage = activeProfile?.activeStage ?? 1

        return VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text("DPI Stage")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                Spacer()
                if let profile = activeProfile {
                    Text(profile.hasIndependentXYDPI
                         ? "\(profile.activeDPI) × \(profile.activeDPIY) DPI"
                         : "\(profile.activeDPI) DPI")
                        .font(.caption.weight(.medium).monospacedDigit())
                        .foregroundStyle(.secondary)
                }
            }

            if !stages.isEmpty {
                HStack(spacing: 6) {
                    ForEach(Array(stages.enumerated()), id: \.offset) { index, dpi in
                        let stageNum = index + 1
                        let isActive = stageNum == activeStage
                        Button {
                            model.setActiveDPIStage(stageNum)
                        } label: {
                            VStack(spacing: 1) {
                                Text("S\(stageNum)")
                                    .font(.system(size: 9, weight: .semibold))
                                    .foregroundStyle(isActive ? Color.white.opacity(0.85) : .secondary)
                                Text("\(dpi)")
                                    .font(.caption.weight(.semibold).monospacedDigit())
                                    .lineLimit(1)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 5)
                            .foregroundStyle(isActive ? Color.white : Color.primary)
                            .background(
                                RoundedRectangle(cornerRadius: 8, style: .continuous)
                                    .fill(isActive ? accentColor : Color.primary.opacity(0.06))
                            )
                            .overlay(
                                RoundedRectangle(cornerRadius: 8, style: .continuous)
                                    .strokeBorder(isActive ? accentColor : Color.primary.opacity(0.08), lineWidth: 0.75)
                            )
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel("DPI Stage \(stageNum): \(dpi)")
                    }
                }
            }
        }
    }

    private var pollingRateSection: some View {
        let currentHz = activeProfile?.pollingRateHz ?? model.pollingRateHz ?? 1000
        return VStack(alignment: .leading, spacing: 6) {
            Text("Polling Rate")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)

            HStack(spacing: 6) {
                ForEach(DeviceDescriptor.supportedPollingRates, id: \.self) { rate in
                    let isActive = currentHz == rate
                    let latency = rate == 1000 ? "1 ms" : (rate == 500 ? "2 ms" : "8 ms")
                    Button {
                        model.setPollingRate(rate)
                    } label: {
                        HStack(spacing: 4) {
                            Text("\(rate) Hz")
                                .font(.caption.weight(.semibold).monospacedDigit())
                            Text("· \(latency)")
                                .font(.caption2.monospacedDigit())
                                .foregroundStyle(isActive ? Color.white.opacity(0.85) : .secondary)
                        }
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 5)
                        .foregroundStyle(isActive ? Color.white : Color.primary)
                        .background(
                            RoundedRectangle(cornerRadius: 8, style: .continuous)
                                .fill(isActive ? accentColor : Color.primary.opacity(0.06))
                        )
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }

    private var remapperSection: some View {
        let tint = remapperColor
        return HStack(spacing: 8) {
            Circle()
                .fill(tint)
                .frame(width: 8, height: 8)
            VStack(alignment: .leading, spacing: 1) {
                if let title = status.remapperTitle {
                    Text(title)
                        .font(.caption.weight(.semibold))
                }
                if let detail = status.remapperDetail {
                    Text(detail)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                } else if status.showPauseResume {
                    Text("Emergency pause: ⌃⌥⌘R")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }
            Spacer(minLength: 4)
            if status.showPauseResume {
                Button(model.remapperPaused ? "Resume" : "Pause") {
                    model.toggleRemapperPause()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
                .disabled(!model.remapperRunning)
            } else if let action = status.recoveryAction, let title = status.recoveryButtonTitle {
                Button(title) {
                    model.performRemapperRecoveryAction(action)
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }
        }
        .padding(9)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(tint.opacity(0.10))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .strokeBorder(tint.opacity(0.22), lineWidth: 0.75)
        )
    }

    private var remapperColor: Color {
        switch model.remapperStatus {
        case .active: return ProfileAccentColor.emerald.color
        case .paused, .recovering, .awaitingConsent, .circuitOpen: return .orange
        case .missingPermission, .failed: return .red
        case .disabled: return .secondary
        }
    }

    private var saveFailureRecoverySection: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Could not save profile changes")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.orange)
            if case let .failed(message) = model.persistenceStatus {
                Text(message)
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
            HStack(spacing: 6) {
                Button("Retry") {
                    if model.flushPendingSave() {
                        NSApplication.shared.terminate(nil)
                    }
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.small)

                Button("Discard & Quit", role: .destructive) {
                    model.discardUnsavedChangesAndMarkClean()
                    NSApplication.shared.terminate(nil)
                }
                .buttonStyle(.bordered)
                .controlSize(.small)

                Button("Cancel") {
                    showSaveFailureRecovery = false
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }
        }
        .padding(9)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(Color.orange.opacity(0.12))
        )
    }

    private var footerSection: some View {
        HStack(spacing: 6) {
            Button {
                openControlCenter()
            } label: {
                Label("Control Center…", systemImage: "slider.horizontal.3")
            }
            .buttonStyle(.borderedProminent)
            .tint(accentColor)
            .controlSize(.small)
            .keyboardShortcut(",")

            if model.hardwareChangesPending {
                Button("Apply") {
                    model.applySelectedProfile(reason: .explicitApply)
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
                .disabled(!(model.profileDraft?.isValid ?? true) || !model.isConnected)
            }

            Spacer(minLength: 4)

            Button {
                model.refreshDeviceState()
            } label: {
                Image(systemName: "arrow.clockwise")
            }
            .buttonStyle(.bordered)
            .controlSize(.small)
            .help("Refresh mouse state")
            .accessibilityLabel("Refresh mouse state")

            Button("Quit") {
                if model.flushPendingSave() {
                    NSApplication.shared.terminate(nil)
                } else {
                    showSaveFailureRecovery = true
                }
            }
            .buttonStyle(.bordered)
            .controlSize(.small)
            .keyboardShortcut("q")
        }
    }
}
