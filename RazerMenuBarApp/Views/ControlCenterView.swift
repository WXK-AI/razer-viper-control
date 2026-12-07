import RazerCore
import SwiftUI

enum ControlCenterDestination: String, CaseIterable, Identifiable, Hashable {
    case overview
    case performance
    case buttons
    case wheel
    case profiles
    case diagnostics

    var id: String { rawValue }

    var title: String {
        switch self {
        case .overview: return "Overview"
        case .performance: return "Performance"
        case .buttons: return "Buttons"
        case .wheel: return "Wheel"
        case .profiles: return "Profiles"
        case .diagnostics: return "Diagnostics"
        }
    }

    var systemImage: String {
        switch self {
        case .overview: return "square.grid.2x2"
        case .performance: return "speedometer"
        case .buttons: return "computermouse"
        case .wheel: return "circle.dotted"
        case .profiles: return "square.stack.3d.up"
        case .diagnostics: return "waveform.path.ecg"
        }
    }
}

struct ControlCenterView: View {
    @ObservedObject var model: AppModel
    @State private var selectedDestination: ControlCenterDestination? = .overview
    @State private var columnVisibility: NavigationSplitViewVisibility = .all

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    private var diagnosticsNeedsAttention: Bool {
        !model.permissions.remapperReady || model.persistenceWarning != nil
    }

    var body: some View {
        NavigationSplitView(columnVisibility: $columnVisibility) {
            sidebarContent
                .navigationSplitViewColumnWidth(min: 200, ideal: 215, max: 245)
        } detail: {
            detailColumn
        }
        .toolbar {
            ToolbarItemGroup(placement: .automatic) {
                profileToolbarPicker
                syncStatusToolbarPill
                Button {
                    model.refreshDeviceState()
                } label: {
                    Image(systemName: "arrow.clockwise")
                }
                .help("Refresh mouse state")
                .accessibilityLabel("Refresh mouse state")
            }
            ToolbarItem(placement: .primaryAction) {
                Button("Apply to Mouse") {
                    model.applySelectedProfile(reason: .explicitApply)
                }
                .buttonStyle(.borderedProminent)
                .tint(accentColor)
                .keyboardShortcut(.return, modifiers: .command)
                .disabled(!(model.profileDraft?.isValid ?? false) || !model.isConnected)
            }
        }
        .frame(minWidth: 780, minHeight: 560)
        .onAppear {
            model.setControlCenterVisible(true)
        }
        .onDisappear {
            model.setControlCenterVisible(false)
        }
    }

    private var sidebarContent: some View {
        VStack(spacing: 0) {
            List(selection: $selectedDestination) {
                ForEach(ControlCenterDestination.allCases) { destination in
                    HStack(spacing: 8) {
                        Image(systemName: destination.systemImage)
                            .foregroundStyle(selectedDestination == destination ? accentColor : .secondary)
                            .frame(width: 18)
                        Text(destination.title)
                        Spacer()
                        if destination == .diagnostics && diagnosticsNeedsAttention {
                            Circle()
                                .fill(Color.orange)
                                .frame(width: 7, height: 7)
                                .accessibilityLabel("Attention needed")
                        }
                    }
                    .tag(destination)
                }
            }
            .listStyle(.sidebar)

            Divider()

            sidebarDeviceFooter
        }
    }

    private var sidebarDeviceFooter: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 8) {
                Image(systemName: model.isConnected ? "computermouse.fill" : "computermouse")
                    .foregroundStyle(model.isConnected ? accentColor : .secondary)
                VStack(alignment: .leading, spacing: 1) {
                    Text("Viper V3 HyperSpeed")
                        .font(.caption.weight(.semibold))
                        .lineLimit(1)
                    Text(model.isConnected ? "Connected" : model.statusMessage)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
            }
            if model.isConnected {
                BatteryBarView(
                    percent: model.batteryPercent,
                    isCharging: model.isCharging,
                    isLow: model.menuStatus.statusItemIsLowBattery
                )
            }
        }
        .padding(12)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var detailColumn: some View {
        VStack(spacing: 0) {
            globalBanners
            destinationView
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    @ViewBuilder
    private var globalBanners: some View {
        let hasWarning = model.warningMessage != nil
        let hasPersistence = model.persistenceWarning != nil
        let hasMapping = model.mappingWarning != nil
        let hasSaveFailure: Bool = {
            if case .failed = model.persistenceStatus { return true }
            return false
        }()

        if hasWarning || hasPersistence || hasMapping || hasSaveFailure {
            VStack(alignment: .leading, spacing: 8) {
                if let warning = model.warningMessage {
                    warningBanner(warning)
                }
                if let persistence = model.persistenceWarning {
                    persistenceWarningBanner(persistence)
                }
                if let mapping = model.mappingWarning {
                    warningBanner(mapping)
                }
                if case let .failed(message) = model.persistenceStatus {
                    Text("Could not save profiles: \(message)")
                        .font(.caption)
                        .foregroundStyle(.orange)
                }
            }
            .padding(.horizontal, 20)
            .padding(.top, 14)
        }
    }

    @ViewBuilder
    private var destinationView: some View {
        switch selectedDestination ?? .overview {
        case .overview:
            OverviewSectionView(model: model) { destination in
                selectedDestination = destination
            }
        case .performance:
            PerformanceSectionView(model: model)
        case .buttons:
            ButtonsSectionView(model: model)
        case .wheel:
            WheelSectionView(model: model)
        case .profiles:
            ProfilesSectionView(model: model)
        case .diagnostics:
            DiagnosticsSectionView(model: model)
        }
    }

    private var profileToolbarPicker: some View {
        Menu {
            ForEach(model.bundle.profiles) { profile in
                Button {
                    model.selectProfile(profile)
                } label: {
                    HStack {
                        Label(profile.name, systemImage: profile.resolvedIconName)
                        if profile.id == model.bundle.selectedProfileID {
                            Image(systemName: "checkmark")
                        }
                    }
                }
            }
        } label: {
            HStack(spacing: 5) {
                Circle()
                    .fill(accentColor)
                    .frame(width: 7, height: 7)
                Text(model.profileName)
                    .lineLimit(1)
            }
        }
        .help("Switch active profile")
    }

    @ViewBuilder
    private var syncStatusToolbarPill: some View {
        let pendingCount = model.pendingHardwareFields.count
        if pendingCount > 0 {
            StatusPill(title: "\(pendingCount) pending", color: .orange)
        } else if model.isConnected {
            StatusPill(title: "Synced", color: ProfileAccentColor.emerald.color)
        } else {
            StatusPill(title: "Offline", color: .secondary)
        }
    }

    private func warningBanner(_ text: String) -> some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: "exclamationmark.triangle.fill")
                .foregroundStyle(.orange)
            VStack(alignment: .leading, spacing: 6) {
                Text(text)
                    .font(.callout)
                    .foregroundStyle(.orange)
                    .fixedSize(horizontal: false, vertical: true)
                HStack(spacing: 8) {
                    if text.localizedCaseInsensitiveContains("Input Monitoring") {
                        Button("Open Input Monitoring") { model.openInputMonitoringSettings() }
                            .controlSize(.small)
                    }
                    if text.localizedCaseInsensitiveContains("Accessibility") {
                        Button("Open Accessibility") { model.openAccessibilitySettings() }
                            .controlSize(.small)
                    }
                }
            }
            Spacer()
        }
        .padding(10)
        .background(RoundedRectangle(cornerRadius: 8, style: .continuous).fill(Color.orange.opacity(0.12)))
    }

    private func persistenceWarningBanner(_ text: String) -> some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: "exclamationmark.triangle.fill")
                .foregroundStyle(.orange)
            VStack(alignment: .leading, spacing: 6) {
                Text(text)
                    .font(.callout)
                    .foregroundStyle(.orange)
                    .fixedSize(horizontal: false, vertical: true)
                HStack(spacing: 8) {
                    if let url = model.quarantinedProfileURL {
                        Button("Reveal File") {
                            model.revealInFinder(url)
                        }
                        .controlSize(.small)
                    }
                    if model.allowsCorruptSourceRecoveryActions {
                        Button("Retry Quarantine") {
                            model.retryQuarantineCorruptProfiles()
                        }
                        .controlSize(.small)
                        Button("Discard Corrupt File and Start Fresh", role: .destructive) {
                            model.confirmDiscardCorruptFile = true
                        }
                        .controlSize(.small)
                    } else {
                        Button("Dismiss") {
                            model.dismissPersistenceWarning()
                        }
                        .controlSize(.small)
                    }
                }
            }
            Spacer()
        }
        .padding(10)
        .background(RoundedRectangle(cornerRadius: 8, style: .continuous).fill(Color.orange.opacity(0.12)))
        .alert("Discard corrupt profile file?", isPresented: $model.confirmDiscardCorruptFile) {
            Button("Cancel", role: .cancel) {}
            Button("Discard Permanently", role: .destructive) {
                model.discardCorruptFileAndStartFresh()
            }
        } message: {
            Text("This permanently deletes the only remaining corrupt profile file. Recovery from that file will become impossible.")
        }
    }
}
