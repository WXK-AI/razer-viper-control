import RazerCore
import SwiftUI

struct PerformanceSectionView: View {
    @ObservedObject var model: AppModel

    private let dpiQuickPresets = [400, 800, 1200, 1600, 2400, 3200, 6400]

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                if let draft = model.profileDraft {
                    dpiChartCard(draft: draft)
                    dpiStagesCard(draft: draft)
                    pollingRateCard(draft: draft)
                    behaviorCard(draft: draft)
                    actionBar(draft: draft)
                } else {
                    EmptyStateView(
                        systemImage: "speedometer",
                        title: "No Active Profile",
                        subtitle: "Create or select a profile to configure DPI stages and polling rate."
                    )
                }
            }
            .padding(20)
        }
    }

    private func dpiChartCard(draft: ProfileDraft) -> some View {
        let parsedX = draft.stageTexts.map { Int($0.trimmingCharacters(in: .whitespacesAndNewlines)) ?? 800 }
        let maxChartDPI = max(3200, parsedX.max() ?? 3200)

        return SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("DPI Stage Curve")
                        .font(.headline)
                    Text("Click any stage bar to make it active. Hardware changes require Apply.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                if let profile = model.selectedProfile {
                    StatusPill(
                        title: profile.hasIndependentXYDPI
                            ? "\(profile.activeDPI) × \(profile.activeDPIY) DPI"
                            : "\(profile.activeDPI) DPI",
                        color: accentColor
                    )
                }
            }

            HStack(alignment: .bottom, spacing: 12) {
                ForEach(Array(parsedX.enumerated()), id: \.offset) { index, dpi in
                    let stageNum = index + 1
                    let isActive = stageNum == draft.activeStage
                    let ratio = min(max(Double(dpi) / Double(maxChartDPI), 0.08), 1.0)
                    Button {
                        var updated = draft
                        updated.activeStage = stageNum
                        model.updateDraft(updated)
                    } label: {
                        VStack(spacing: 6) {
                            Text("\(dpi)")
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .foregroundStyle(isActive ? accentColor : .secondary)
                            GeometryReader { proxy in
                                let barHeight = max(12, proxy.size.height * ratio)
                                VStack {
                                    Spacer(minLength: 0)
                                    RoundedRectangle(cornerRadius: 7, style: .continuous)
                                        .fill(isActive ? accentColor : Color.primary.opacity(0.14))
                                        .frame(height: barHeight)
                                }
                            }
                            .frame(height: 82)
                            Text("S\(stageNum)")
                                .font(.caption.weight(isActive ? .bold : .medium))
                                .foregroundStyle(isActive ? .primary : .secondary)
                        }
                        .frame(maxWidth: .infinity)
                        .padding(6)
                        .background(
                            RoundedRectangle(cornerRadius: 10, style: .continuous)
                                .fill(isActive ? accentColor.opacity(0.08) : Color.clear)
                        )
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel("Select DPI stage \(stageNum), \(dpi) DPI")
                }
            }
            .padding(.top, 4)
        }
    }

    private func dpiStagesCard(draft: ProfileDraft) -> some View {
        SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("DPI Stages")
                        .font(.headline)
                    Text("Range \(DeviceDescriptor.minDPI)–\(DeviceDescriptor.maxDPI) DPI, up to \(DeviceDescriptor.maxDPIStages) stages.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Toggle(
                    "Separate X / Y DPI",
                    isOn: Binding(
                        get: { draft.independentXYEnabled },
                        set: { enabled in
                            var updated = draft
                            updated.independentXYEnabled = enabled
                            if enabled {
                                while updated.stageYTexts.count < updated.stageTexts.count {
                                    updated.stageYTexts.append(updated.stageTexts[updated.stageYTexts.count])
                                }
                                if updated.stageYTexts.count > updated.stageTexts.count {
                                    updated.stageYTexts = Array(updated.stageYTexts.prefix(updated.stageTexts.count))
                                }
                            } else {
                                updated.stageYTexts = updated.stageTexts
                            }
                            model.updateDraft(updated)
                        }
                    )
                )
                .toggleStyle(.switch)
            }

            if let error = draft.activeStageError {
                Text(error)
                    .font(.caption)
                    .foregroundStyle(.orange)
            }

            VStack(spacing: 10) {
                ForEach(draft.stageTexts.indices, id: \.self) { index in
                    stageRow(draft: draft, index: index)
                }
            }

            HStack {
                Button {
                    var updated = draft
                    guard updated.stageTexts.count < DeviceDescriptor.maxDPIStages else { return }
                    let lastX = updated.stageTexts.last ?? "800"
                    let lastY = updated.stageYTexts.last ?? lastX
                    updated.stageTexts.append(lastX)
                    updated.stageYTexts.append(lastY)
                    model.updateDraft(updated)
                } label: {
                    Label("Add Stage", systemImage: "plus")
                }
                .disabled(draft.stageTexts.count >= DeviceDescriptor.maxDPIStages)

                Button {
                    var updated = draft
                    guard updated.stageTexts.count > 1 else { return }
                    updated.stageTexts.removeLast()
                    if updated.stageYTexts.count > updated.stageTexts.count {
                        updated.stageYTexts.removeLast(updated.stageYTexts.count - updated.stageTexts.count)
                    }
                    updated.activeStage = min(updated.activeStage, updated.stageTexts.count)
                    model.updateDraft(updated)
                } label: {
                    Label("Remove Last", systemImage: "minus")
                }
                .disabled(draft.stageTexts.count <= 1)

                Spacer()
            }
        }
    }

    private func stageRow(draft: ProfileDraft, index: Int) -> some View {
        let stageNum = index + 1
        let isActive = stageNum == draft.activeStage
        let currentX = Double(Int(draft.stageTexts[index].trimmingCharacters(in: .whitespacesAndNewlines)) ?? 800)
        let clampedX = min(max(currentX, Double(DeviceDescriptor.minDPI)), Double(DeviceDescriptor.maxDPI))

        return VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 10) {
                Button {
                    var updated = draft
                    updated.activeStage = stageNum
                    model.updateDraft(updated)
                } label: {
                    HStack(spacing: 6) {
                        Image(systemName: isActive ? "largecircle.fill.circle" : "circle")
                            .foregroundStyle(isActive ? accentColor : .secondary)
                        Text("Stage \(stageNum)")
                            .font(.subheadline.weight(.semibold))
                    }
                }
                .buttonStyle(.plain)

                if draft.independentXYEnabled {
                    Text("X")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .frame(width: 14)
                }

                Slider(
                    value: Binding(
                        get: { clampedX },
                        set: { newValue in
                            let snapped = Int((newValue / 50.0).rounded()) * 50
                            let clamped = min(max(snapped, DeviceDescriptor.minDPI), DeviceDescriptor.maxDPI)
                            var updated = draft
                            updated.stageTexts[index] = String(clamped)
                            if !updated.independentXYEnabled, index < updated.stageYTexts.count {
                                updated.stageYTexts[index] = String(clamped)
                            }
                            model.updateDraft(updated)
                        }
                    ),
                    in: Double(DeviceDescriptor.minDPI)...Double(DeviceDescriptor.maxDPI),
                    step: 50
                )

                TextField(
                    "DPI",
                    text: Binding(
                        get: { draft.stageTexts[index] },
                        set: { newValue in
                            var updated = draft
                            updated.stageTexts[index] = newValue
                            if !updated.independentXYEnabled, index < updated.stageYTexts.count {
                                updated.stageYTexts[index] = newValue
                            }
                            model.updateDraft(updated)
                        }
                    )
                )
                .textFieldStyle(.roundedBorder)
                .monospacedDigit()
                .frame(width: 82)
            }

            if let error = draft.stageErrors[index] {
                Text(error)
                    .font(.caption)
                    .foregroundStyle(.orange)
            }

            if draft.independentXYEnabled && index < draft.stageYTexts.count {
                let currentY = Double(Int(draft.stageYTexts[index].trimmingCharacters(in: .whitespacesAndNewlines)) ?? Int(clampedX))
                let clampedY = min(max(currentY, Double(DeviceDescriptor.minDPI)), Double(DeviceDescriptor.maxDPI))

                HStack(spacing: 10) {
                    Spacer().frame(width: 72)
                    Text("Y")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .frame(width: 14)

                    Slider(
                        value: Binding(
                            get: { clampedY },
                            set: { newValue in
                                let snapped = Int((newValue / 50.0).rounded()) * 50
                                let clamped = min(max(snapped, DeviceDescriptor.minDPI), DeviceDescriptor.maxDPI)
                                var updated = draft
                                updated.stageYTexts[index] = String(clamped)
                                model.updateDraft(updated)
                            }
                        ),
                        in: Double(DeviceDescriptor.minDPI)...Double(DeviceDescriptor.maxDPI),
                        step: 50
                    )

                    TextField(
                        "Y DPI",
                        text: Binding(
                            get: { draft.stageYTexts[index] },
                            set: { newValue in
                                var updated = draft
                                updated.stageYTexts[index] = newValue
                                model.updateDraft(updated)
                            }
                        )
                    )
                    .textFieldStyle(.roundedBorder)
                    .monospacedDigit()
                    .frame(width: 82)
                }

                if index < draft.stageYErrors.count, let errorY = draft.stageYErrors[index] {
                    Text("Y axis: \(errorY)")
                        .font(.caption)
                        .foregroundStyle(.orange)
                }
            }

            HStack(spacing: 5) {
                Text("Quick:")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                ForEach(dpiQuickPresets, id: \.self) { preset in
                    Button("\(preset)") {
                        var updated = draft
                        updated.stageTexts[index] = String(preset)
                        if index < updated.stageYTexts.count {
                            updated.stageYTexts[index] = String(preset)
                        }
                        model.updateDraft(updated)
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.mini)
                }
            }
        }
        .padding(10)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(isActive ? accentColor.opacity(0.06) : Color.primary.opacity(0.03))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(isActive ? accentColor.opacity(0.35) : Color.primary.opacity(0.06), lineWidth: 1)
        )
    }

    private func pollingRateCard(draft: ProfileDraft) -> some View {
        SurfaceCard {
            Text("Polling Rate")
                .font(.headline)
            Text("Controls how often the Razer Viper V3 HyperSpeed reports movement to macOS.")
                .font(.caption)
                .foregroundStyle(.secondary)

            HStack(spacing: 10) {
                pollingCardOption(
                    rate: 125,
                    latency: "8.0 ms",
                    caption: "Battery saver",
                    draft: draft
                )
                pollingCardOption(
                    rate: 500,
                    latency: "2.0 ms",
                    caption: "Balanced",
                    draft: draft
                )
                pollingCardOption(
                    rate: 1000,
                    latency: "1.0 ms",
                    caption: "Esports",
                    draft: draft
                )
            }

            if let error = draft.pollingError {
                Text(error)
                    .font(.caption)
                    .foregroundStyle(.orange)
            }
        }
    }

    private func pollingCardOption(rate: Int, latency: String, caption: String, draft: ProfileDraft) -> some View {
        let selected = draft.pollingRateHz == rate
        return Button {
            var updated = draft
            updated.pollingRateHz = rate
            model.updateDraft(updated)
        } label: {
            VStack(alignment: .leading, spacing: 3) {
                Text("\(rate) Hz")
                    .font(.headline.monospacedDigit())
                Text("\(latency) • \(caption)")
                    .font(.caption2)
                    .foregroundStyle(selected ? Color.white.opacity(0.85) : .secondary)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(10)
            .foregroundStyle(selected ? Color.white : Color.primary)
            .background(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .fill(selected ? accentColor : Color.primary.opacity(0.05))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(selected ? accentColor : Color.primary.opacity(0.08), lineWidth: 1)
            )
        }
        .buttonStyle(.plain)
    }

    private func behaviorCard(draft: ProfileDraft) -> some View {
        SurfaceCard {
            Text("Hardware Reapply")
                .font(.headline)
            Toggle(
                "Auto-reapply profile on launch and reconnect",
                isOn: Binding(
                    get: { draft.autoReapplyEnabled },
                    set: { newValue in
                        var updated = draft
                        updated.autoReapplyEnabled = newValue
                        model.updateDraft(updated)
                    }
                )
            )
        }
    }

    private func actionBar(draft: ProfileDraft) -> some View {
        HStack {
            Button("Apply to Mouse") {
                model.applySelectedProfile(reason: .explicitApply)
            }
            .buttonStyle(.borderedProminent)
            .tint(accentColor)
            .disabled(!draft.isValid || !model.isConnected)

            Button("Refresh from Mouse") {
                model.refreshDeviceState()
            }
            .buttonStyle(.bordered)

            Spacer()

            if model.hardwareChangesPending {
                StatusPill(title: "Pending hardware apply", color: .orange)
            }
        }
    }
}
