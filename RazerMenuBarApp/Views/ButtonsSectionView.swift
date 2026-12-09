import AppKit
import RazerCore
import SwiftUI
import UniformTypeIdentifiers

struct ButtonsSectionView: View {
    @ObservedObject var model: AppModel
    @State private var selectedControl: PhysicalControl = .sideButton1
    @State private var openURLString = "https://"

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                if let profile = model.selectedProfile, let draft = model.profileDraft {
                    masterControlCard(profile: profile, draft: draft)
                    workspaceSplit(profile: profile)
                } else {
                    EmptyStateView(
                        systemImage: "computermouse",
                        title: "No Active Profile",
                        subtitle: "Select a profile to remap buttons and scroll wheel actions."
                    )
                }
            }
            .padding(20)
        }
        .background(ShortcutCaptureMonitor(model: model))
        .onAppear {
            syncURLField(for: selectedControl)
        }
        .onChange(of: selectedControl) { newControl in
            syncURLField(for: newControl)
        }
        .alert(
            "Enable software remapper?",
            isPresented: Binding(
                get: { model.confirmArmRemapper },
                set: { newValue in
                    if !newValue { model.cancelArmRemapperConfirmation() }
                    else { model.confirmArmRemapper = true }
                }
            )
        ) {
            Button("Arm Remapper", role: .none) {
                model.armRemapperForSession()
            }
            Button("Cancel", role: .cancel) {
                model.cancelArmRemapperConfirmation()
            }
        } message: {
            Text("Software remapping affects every mouse and trackpad in this login session.")
        }
    }

    private func masterControlCard(profile: MouseProfile, draft: ProfileDraft) -> some View {
        SurfaceCard {
            HStack(alignment: .center, spacing: 12) {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 8) {
                        Text("Software Remapper")
                            .font(.headline)
                        StatusPill(title: model.remapperStatus.title, color: remapperStatusColor)
                    }
                    Text("Remaps apply session-wide across all mice and trackpads while armed. Requires Input Monitoring & Accessibility.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }

                Spacer()

                HStack(spacing: 8) {
                    Toggle(
                        "Enable",
                        isOn: Binding(
                            get: { draft.remapperEnabled },
                            set: { model.setRemapperEnabled($0, on: draft) }
                        )
                    )
                    .toggleStyle(.switch)
                    .disabled(!model.permissions.remapperReady && !draft.remapperEnabled)
                }
            }

            Divider()

            HStack(spacing: 10) {
                if model.remapperStatus == .active || model.remapperStatus == .paused || model.remapperStatus == .recovering {
                    Button(model.remapperPaused ? "Resume Remapper" : "Pause Remapper") {
                        model.toggleRemapperPause()
                    }
                    .buttonStyle(.bordered)
                    .disabled(!model.remapperRunning)
                }
                if let action = model.remapperStatus.recoveryAction {
                    Button(action.buttonTitle) {
                        model.performRemapperRecoveryAction(action)
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(accentColor)
                }
                Button("Reset Controls") {
                    model.resetSelectedProfileControls()
                }
                .buttonStyle(.bordered)

                Spacer()

                HStack(spacing: 5) {
                    Text("Emergency pause")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    KeycapBadge(text: "⌃⌥⌘R")
                }
            }

            if !model.permissions.remapperReady {
                Text("Missing permissions: \(model.permissions.summary)")
                    .font(.caption)
                    .foregroundStyle(.orange)
            }
        }
    }

    private var remapperStatusColor: Color {
        switch model.remapperStatus {
        case .active: return ProfileAccentColor.emerald.color
        case .paused, .recovering, .awaitingConsent, .circuitOpen: return .orange
        case .missingPermission, .failed: return .red
        case .disabled: return .secondary
        }
    }

    private func workspaceSplit(profile: MouseProfile) -> some View {
        HStack(alignment: .top, spacing: 16) {
            VStack(alignment: .leading, spacing: 12) {
                SurfaceCard {
                    Text("Interactive Mouse Map")
                        .font(.headline)
                    ViperV3DiagramView(profile: profile, selectedControl: $selectedControl)
                }

                SurfaceCard {
                    Text("All Controls")
                        .font(.subheadline.weight(.semibold))
                    VStack(spacing: 4) {
                        ForEach(PhysicalControl.assignableControls) { control in
                            let current = InputRemapperEngine.resolvedButtonAction(for: control, in: profile.buttonMappings)
                            let isSelected = selectedControl == control
                            Button {
                                selectedControl = control
                            } label: {
                                HStack {
                                    Text(control.displayName)
                                        .font(.caption.weight(isSelected ? .semibold : .regular))
                                    Spacer()
                                    Text(current.displayName)
                                        .font(.caption2)
                                        .foregroundStyle(current == .passthrough ? .secondary : accentColor)
                                        .lineLimit(1)
                                }
                                .padding(.horizontal, 8)
                                .padding(.vertical, 5)
                                .background(
                                    RoundedRectangle(cornerRadius: 6, style: .continuous)
                                        .fill(isSelected ? accentColor.opacity(0.14) : Color.clear)
                                )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }
            }
            .frame(minWidth: 310, idealWidth: 330, maxWidth: 350)

            inspectorCard(for: selectedControl, profile: profile)
                .frame(maxWidth: .infinity)
        }
    }

    private func inspectorCard(for control: PhysicalControl, profile: MouseProfile) -> some View {
        let current = InputRemapperEngine.resolvedButtonAction(for: control, in: profile.buttonMappings)

        return SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text(control.displayName)
                        .font(.title3.bold())
                    Text("Current: \(current.displayName)")
                        .font(.caption)
                        .foregroundStyle(current == .passthrough ? .secondary : accentColor)
                }
                Spacer()
                if current != .passthrough {
                    Button("Reset to Default") {
                        setAction(.passthrough, control: control, profile: profile)
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                }
            }

            Divider()

            VStack(alignment: .leading, spacing: 10) {
                Text("Quick Actions")
                    .font(.subheadline.weight(.semibold))

                HStack(spacing: 8) {
                    quickActionButton("Default", active: current == .passthrough) {
                        setAction(.passthrough, control: control, profile: profile)
                    }
                    quickActionButton("Disabled", active: current == .disabled) {
                        setAction(.disabled, control: control, profile: profile)
                    }
                }

                Menu {
                    ForEach(MouseButtonTarget.allCases, id: \.self) { target in
                        Button(target.displayName) {
                            setAction(.mouseButton(target), control: control, profile: profile)
                        }
                    }
                } label: {
                    Label(mouseButtonMenuTitle(current), systemImage: "computermouse")
                }

                Menu {
                    Button("Next DPI Stage") { setAction(.nextDPIStage, control: control, profile: profile) }
                    Button("Previous DPI Stage") { setAction(.previousDPIStage, control: control, profile: profile) }
                    Divider()
                    Button("Next Profile") { setAction(.nextProfile, control: control, profile: profile) }
                    Button("Previous Profile") { setAction(.previousProfile, control: control, profile: profile) }
                } label: {
                    Label(cycleActionMenuTitle(current), systemImage: "arrow.triangle.2.circlepath")
                }
            }

            Divider()

            shortcutInspectorSection(control: control, current: current, profile: profile)

            Divider()

            appAndURLInspectorSection(control: control, current: current, profile: profile)
        }
    }

    private func quickActionButton(_ title: String, active: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .font(.caption.weight(.semibold))
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .foregroundStyle(active ? Color.white : Color.primary)
                .background(
                    RoundedRectangle(cornerRadius: 7, style: .continuous)
                        .fill(active ? accentColor : Color.primary.opacity(0.07))
                )
        }
        .buttonStyle(.plain)
    }

    private func mouseButtonMenuTitle(_ action: ButtonAction) -> String {
        if case let .mouseButton(target) = action {
            return "Mouse Button: \(target.displayName)"
        }
        return "Map to Mouse Button…"
    }

    private func cycleActionMenuTitle(_ action: ButtonAction) -> String {
        switch action {
        case .nextDPIStage, .previousDPIStage, .nextProfile, .previousProfile:
            return "Cycle: \(action.displayName)"
        default:
            return "DPI / Profile Cycle…"
        }
    }

    private func shortcutInspectorSection(control: PhysicalControl, current: ButtonAction, profile: MouseProfile) -> some View {
        let isCapturing = model.shortcutCaptureControl == control
        let activeShortcut: RazerCore.KeyboardShortcut? = {
            if case let .keyboardShortcut(shortcut) = current { return shortcut }
            return nil
        }()

        return VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text("Keyboard Shortcut")
                    .font(.subheadline.weight(.semibold))
                Spacer()
                if let activeShortcut {
                    KeycapBadge(text: activeShortcut.displayName)
                }
            }

            HStack(spacing: 8) {
                Button {
                    model.shortcutCaptureControl = isCapturing ? nil : control
                } label: {
                    Label(
                        isCapturing ? "Press shortcut keys (Esc cancels)…" : "Record Shortcut",
                        systemImage: isCapturing ? "record.circle" : "keyboard"
                    )
                }
                .buttonStyle(.borderedProminent)
                .tint(isCapturing ? .blue : accentColor)

                if isCapturing {
                    Button("Cancel") {
                        model.shortcutCaptureControl = nil
                    }
                    .buttonStyle(.bordered)
                }
            }

            Text("macOS Presets")
                .font(.caption)
                .foregroundStyle(.secondary)

            LazyVGrid(columns: [GridItem(.adaptive(minimum: 112), spacing: 6)], spacing: 6) {
                ForEach(ShortcutPreset.macOSPresets) { preset in
                    let matches = activeShortcut == preset.shortcut
                    Button {
                        setAction(.keyboardShortcut(preset.shortcut), control: control, profile: profile)
                    } label: {
                        HStack(spacing: 4) {
                            Text(preset.title)
                                .font(.caption2.weight(.medium))
                                .lineLimit(1)
                            Spacer(minLength: 2)
                            Text(preset.shortcut.displayName)
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(matches ? Color.white.opacity(0.9) : .secondary)
                        }
                        .padding(.horizontal, 8)
                        .padding(.vertical, 5)
                        .foregroundStyle(matches ? Color.white : Color.primary)
                        .background(
                            RoundedRectangle(cornerRadius: 7, style: .continuous)
                                .fill(matches ? accentColor : Color.primary.opacity(0.05))
                        )
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }

    private func appAndURLInspectorSection(control: PhysicalControl, current: ButtonAction, profile: MouseProfile) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Launch App or Open URL")
                .font(.subheadline.weight(.semibold))

            HStack(spacing: 8) {
                if case let .openApp(path) = current {
                    Image(nsImage: NSWorkspace.shared.icon(forFile: path))
                        .resizable()
                        .frame(width: 22, height: 22)
                    Text(URL(fileURLWithPath: path).deletingPathExtension().lastPathComponent)
                        .font(.callout)
                        .lineLimit(1)
                }
                Button("Choose Application…") {
                    let panel = NSOpenPanel()
                    panel.allowedContentTypes = [.application]
                    panel.canChooseDirectories = false
                    panel.canChooseFiles = true
                    panel.allowsMultipleSelection = false
                    if panel.runModal() == .OK, let url = panel.url {
                        setAction(.openApp(url.path), control: control, profile: profile)
                    }
                }
                .buttonStyle(.bordered)
            }

            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 8) {
                    TextField("https://example.com", text: $openURLString)
                        .textFieldStyle(.roundedBorder)
                    Button("Set URL") {
                        if let normalized = ButtonActionValidator.normalizedOpenURL(openURLString) {
                            setAction(.openURL(normalized), control: control, profile: profile)
                        }
                    }
                    .buttonStyle(.bordered)
                    .disabled(ButtonActionValidator.validateOpenURL(openURLString) != nil)
                }
                if let error = ButtonActionValidator.validateOpenURL(openURLString),
                   openURLString.trimmingCharacters(in: .whitespacesAndNewlines) != "https://" {
                    Text(urlValidationMessage(error))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }
        }
    }

    private func syncURLField(for control: PhysicalControl) {
        guard let profile = model.selectedProfile else { return }
        let action = InputRemapperEngine.resolvedButtonAction(for: control, in: profile.buttonMappings)
        if case let .openURL(url) = action {
            openURLString = url
        } else {
            openURLString = "https://"
        }
    }

    private func urlValidationMessage(_ error: ButtonActionValidator.ValidationError) -> String {
        switch error {
        case .empty: return "Enter a URL."
        case .invalidScheme: return "Use an http:// or https:// URL with a host."
        case .missingHost: return "URL must include a host."
        }
    }

    private func setAction(_ action: ButtonAction, control: PhysicalControl, profile: MouseProfile) {
        var updated = profile
        updated.buttonMappings[control] = action
        if control == .wheelClick {
            updated.buttonMappings.removeValue(forKey: .middleClick)
        }
        model.updateProfile(updated)
    }
}

private struct ShortcutCaptureMonitor: View {
    @ObservedObject var model: AppModel
    @State private var monitor: Any?

    var body: some View {
        Color.clear
            .frame(width: 0, height: 0)
            .onChange(of: model.shortcutCaptureControl) { control in
                if let monitor {
                    NSEvent.removeMonitor(monitor)
                    self.monitor = nil
                }
                guard let control else { return }
                monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in
                    if event.keyCode == 53 {
                        model.shortcutCaptureControl = nil
                        return nil
                    }
                    let keyCode = UInt16(event.keyCode)
                    guard keyCode <= ProfileSafetyLimits.maximumVirtualKeyCode else {
                        return nil
                    }
                    let flags = UInt64(event.modifierFlags.intersection([.command, .option, .control, .shift]).rawValue)
                    let shortcut = RazerCore.KeyboardShortcut(keyCode: keyCode, modifierFlags: flags)
                    if var profile = model.selectedProfile {
                        profile.buttonMappings[control] = .keyboardShortcut(shortcut)
                        if control == .wheelClick {
                            profile.buttonMappings.removeValue(forKey: .middleClick)
                        }
                        model.updateProfile(profile)
                    }
                    model.shortcutCaptureControl = nil
                    return nil
                }
            }
            .onDisappear {
                if let monitor {
                    NSEvent.removeMonitor(monitor)
                    self.monitor = nil
                }
                model.shortcutCaptureControl = nil
            }
    }
}
