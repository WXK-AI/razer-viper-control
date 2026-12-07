import RazerCore
import SwiftUI

struct WheelSectionView: View {
    @ObservedObject var model: AppModel

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                if let profile = model.selectedProfile {
                    hardwareWheelCard(profile: profile)
                    softwareScrollCard(profile: profile)
                } else {
                    EmptyStateView(
                        systemImage: "circle.dotted",
                        title: "No Active Profile",
                        subtitle: "Select a profile to customize wheel and scroll behavior."
                    )
                }
            }
            .padding(20)
        }
        .onAppear {
            model.probeWheelHardware()
        }
    }

    private func hardwareWheelCard(profile: MouseProfile) -> some View {
        SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Hardware Wheel (Device Firmware)")
                        .font(.headline)
                    Text("Commands sent over HID feature reports when supported by firmware.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Button("Re-probe") {
                    model.probeWheelHardware()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            Divider()

            capabilityRow("Scroll mode", result: model.wheelCapability.scrollMode)
            capabilityRow("Acceleration", result: model.wheelCapability.acceleration)
            capabilityRow("Smart reel", result: model.wheelCapability.smartReel)

            if model.wheelCapability.scrollMode == .supported {
                Picker("Scroll mode", selection: hardwareModeBinding(profile: profile)) {
                    Text("Not set").tag(Optional<ScrollWheelMode>.none)
                    ForEach(ScrollWheelMode.allCases, id: \.self) { mode in
                        Text(mode.displayName).tag(Optional(mode))
                    }
                }
            }
            if model.wheelCapability.acceleration == .supported {
                Toggle("Acceleration", isOn: hardwareBoolBinding(profile: profile, keyPath: \.accelerationEnabled))
            }
            if model.wheelCapability.smartReel == .supported {
                Toggle("Smart reel", isOn: hardwareBoolBinding(profile: profile, keyPath: \.smartReelEnabled))
            }
        }
    }

    private func capabilityRow(_ title: String, result: CapabilityResult) -> some View {
        HStack {
            Text(title)
                .font(.callout)
            Spacer()
            StatusPill(
                title: result.displayName,
                color: result == .supported ? ProfileAccentColor.emerald.color : .secondary
            )
        }
    }

    private func softwareScrollCard(profile: MouseProfile) -> some View {
        let software = profile.wheelSettings.software

        return SurfaceCard {
            Text("Software Scroll Tuning")
                .font(.headline)
            Text("Runs through the session CGEvent tap while the software remapper is active and affects all mice/trackpads.")
                .font(.caption)
                .foregroundStyle(.secondary)

            Divider()

            VStack(alignment: .leading, spacing: 8) {
                Text("Scroll Direction")
                    .font(.subheadline.weight(.semibold))
                HStack(spacing: 10) {
                    directionCard(
                        title: "Normal",
                        subtitle: "Traditional mouse wheel direction",
                        systemImage: "arrow.up.arrow.down",
                        selected: software.scrollDirection == .normal
                    ) {
                        var updated = profile
                        updated.wheelSettings.software.scrollDirection = .normal
                        model.updateProfile(updated)
                    }

                    directionCard(
                        title: "Inverted (Natural)",
                        subtitle: "Content follows finger movement",
                        systemImage: "hand.draw",
                        selected: software.scrollDirection == .inverted
                    ) {
                        var updated = profile
                        updated.wheelSettings.software.scrollDirection = .inverted
                        model.updateProfile(updated)
                    }
                }
            }

            Divider()

            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text("Vertical Speed Multiplier")
                        .font(.subheadline.weight(.semibold))
                    Spacer()
                    Text(String(format: "%.2f×", software.verticalSpeedMultiplier))
                        .font(.callout.weight(.semibold).monospacedDigit())
                        .foregroundStyle(accentColor)
                }

                Slider(
                    value: Binding(
                        get: { software.verticalSpeedMultiplier },
                        set: { newValue in
                            var updated = profile
                            updated.wheelSettings.software.verticalSpeedMultiplier = newValue
                            model.updateProfile(updated)
                        }
                    ),
                    in: SoftwareWheelSettings.minimumSpeedMultiplier...SoftwareWheelSettings.maximumSpeedMultiplier
                )

                HStack(spacing: 6) {
                    ForEach([0.5, 1.0, 1.5, 2.0, 3.0], id: \.self) { preset in
                        Button(String(format: "%.1f×", preset)) {
                            var updated = profile
                            updated.wheelSettings.software.verticalSpeedMultiplier = preset
                            model.updateProfile(updated)
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.mini)
                    }
                }
            }

            Divider()

            Picker(
                "Horizontal scroll modifier",
                selection: Binding(
                    get: { software.horizontalScrollModifier },
                    set: { newValue in
                        var updated = profile
                        updated.wheelSettings.software.horizontalScrollModifier = newValue
                        model.updateProfile(updated)
                    }
                )
            ) {
                ForEach(HorizontalScrollModifier.allCases, id: \.self) { modifier in
                    Text(modifier.displayName).tag(modifier)
                }
            }
            .pickerStyle(.segmented)

            Divider()

            HStack {
                wheelActionPicker("Wheel up override", control: .wheelUp, profile: profile)
                Spacer()
                wheelActionPicker("Wheel down override", control: .wheelDown, profile: profile)
            }
        }
    }

    private func directionCard(
        title: String,
        subtitle: String,
        systemImage: String,
        selected: Bool,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            HStack(spacing: 10) {
                Image(systemName: systemImage)
                    .font(.title3)
                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                        .font(.subheadline.weight(.semibold))
                    Text(subtitle)
                        .font(.caption2)
                        .foregroundStyle(selected ? Color.white.opacity(0.85) : .secondary)
                }
                Spacer()
            }
            .padding(10)
            .foregroundStyle(selected ? Color.white : Color.primary)
            .background(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .fill(selected ? accentColor : Color.primary.opacity(0.05))
            )
        }
        .buttonStyle(.plain)
    }

    private func hardwareModeBinding(profile: MouseProfile) -> Binding<ScrollWheelMode?> {
        Binding(
            get: { model.bundle.profiles.first(where: { $0.id == profile.id })?.wheelSettings.hardware.scrollMode },
            set: { newValue in
                var updated = profile
                updated.wheelSettings.hardware.scrollMode = newValue
                model.updateProfile(updated)
            }
        )
    }

    private func hardwareBoolBinding(profile: MouseProfile, keyPath: WritableKeyPath<HardwareWheelSettings, Bool?>) -> Binding<Bool> {
        Binding(
            get: { model.bundle.profiles.first(where: { $0.id == profile.id })?.wheelSettings.hardware[keyPath: keyPath] ?? false },
            set: { newValue in
                var updated = profile
                updated.wheelSettings.hardware[keyPath: keyPath] = newValue
                model.updateProfile(updated)
            }
        )
    }

    @ViewBuilder
    private func wheelActionPicker(_ title: String, control: PhysicalControl, profile: MouseProfile) -> some View {
        let current = control == .wheelUp
            ? profile.wheelSettings.software.wheelUpAction
            : profile.wheelSettings.software.wheelDownAction
        Menu {
            Button("Use button mapping") { setWheelAction(nil, control: control, profile: profile) }
            Button("Disabled") { setWheelAction(.disabled, control: control, profile: profile) }
            Divider()
            Button("Next DPI Stage") { setWheelAction(.nextDPIStage, control: control, profile: profile) }
            Button("Previous DPI Stage") { setWheelAction(.previousDPIStage, control: control, profile: profile) }
            Button("Next Profile") { setWheelAction(.nextProfile, control: control, profile: profile) }
            Button("Previous Profile") { setWheelAction(.previousProfile, control: control, profile: profile) }
        } label: {
            Label("\(title): \(current?.displayName ?? "Use button mapping")", systemImage: "chevron.up.chevron.down")
        }
    }

    private func setWheelAction(_ action: ButtonAction?, control: PhysicalControl, profile: MouseProfile) {
        var updated = profile
        if control == .wheelUp {
            updated.wheelSettings.software.wheelUpAction = action
        } else {
            updated.wheelSettings.software.wheelDownAction = action
        }
        model.updateProfile(updated)
    }
}
