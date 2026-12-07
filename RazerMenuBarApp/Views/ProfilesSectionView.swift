import AppKit
import RazerCore
import SwiftUI
import UniformTypeIdentifiers

struct ProfilesSectionView: View {
    @ObservedObject var model: AppModel
    @State private var importStatusMessage: String?
    @State private var importStatusIsError = false

    private var accentColor: Color {
        model.selectedProfile?.resolvedAccentColor.color ?? ProfileAccentColor.emerald.color
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                profileLibraryCard
                if let message = importStatusMessage {
                    StatusPill(
                        title: message,
                        color: importStatusIsError ? .orange : ProfileAccentColor.emerald.color,
                        systemImage: importStatusIsError ? "exclamationmark.triangle" : "checkmark.circle"
                    )
                }
                if let profile = model.selectedProfile {
                    profileAppearanceCard(profile: profile)
                    perAppSwitchingCard(profile: profile)
                }
            }
            .padding(20)
        }
    }

    private var profileLibraryCard: some View {
        SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Profile Library")
                        .font(.headline)
                    Text("\(model.bundle.profiles.count) of \(ProfileSafetyLimits.maximumProfiles) profiles")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                HStack(spacing: 6) {
                    Button {
                        model.addProfile()
                    } label: {
                        Label("New", systemImage: "plus")
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)

                    Menu {
                        ForEach(ProfilePreset.all) { preset in
                            Button {
                                model.addProfile(from: preset)
                            } label: {
                                Label("\(preset.name) — \(preset.subtitle)", systemImage: preset.icon.rawValue)
                            }
                        }
                    } label: {
                        Label("Preset", systemImage: "wand.and.stars")
                    }
                    .controlSize(.small)

                    Button {
                        model.duplicateSelectedProfile()
                    } label: {
                        Label("Duplicate", systemImage: "plus.square.on.square")
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                    .disabled(model.selectedProfile == nil)
                }
            }

            Divider()

            VStack(spacing: 6) {
                ForEach(model.bundle.profiles) { profile in
                    let isSelected = profile.id == model.bundle.selectedProfileID
                    let chipColor = profile.resolvedAccentColor.color
                    Button {
                        model.selectProfile(profile)
                    } label: {
                        HStack(spacing: 10) {
                            Image(systemName: profile.resolvedIconName)
                                .font(.callout.weight(.semibold))
                                .foregroundStyle(chipColor)
                                .frame(width: 28, height: 28)
                                .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(chipColor.opacity(0.14)))

                            VStack(alignment: .leading, spacing: 2) {
                                HStack(spacing: 6) {
                                    Text(profile.name)
                                        .font(.subheadline.weight(isSelected ? .bold : .medium))
                                    if isSelected {
                                        StatusPill(title: "Active", color: chipColor)
                                    }
                                }
                                Text("\(profile.activeDPI) DPI • \(profile.pollingRateHz) Hz • \(profile.associatedAppBundleIDs.count) bound app(s)")
                                    .font(.caption2.monospacedDigit())
                                    .foregroundStyle(.secondary)
                            }

                            Spacer()
                        }
                        .padding(8)
                        .background(
                            RoundedRectangle(cornerRadius: 9, style: .continuous)
                                .fill(isSelected ? chipColor.opacity(0.08) : Color.primary.opacity(0.03))
                        )
                        .overlay(
                            RoundedRectangle(cornerRadius: 9, style: .continuous)
                                .strokeBorder(isSelected ? chipColor.opacity(0.45) : Color.primary.opacity(0.06), lineWidth: 1)
                        )
                    }
                    .buttonStyle(.plain)
                }
            }

            Divider()

            HStack(spacing: 8) {
                Menu("Import JSON…") {
                    Button("Import & Merge with Existing…") {
                        runImportPanel(mode: .merge)
                    }
                    Button("Import & Replace All Profiles…") {
                        runImportPanel(mode: .replaceAll)
                    }
                }
                .controlSize(.small)

                Menu("Export JSON…") {
                    Button("Export Selected Profile…") {
                        runExportPanel(allProfiles: false)
                    }
                    Button("Export All Profiles…") {
                        runExportPanel(allProfiles: true)
                    }
                }
                .controlSize(.small)

                Spacer()

                Button("Delete Selected", role: .destructive) {
                    model.deleteSelectedProfile()
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
                .disabled(model.bundle.profiles.count <= 1)
            }
        }
    }

    private func profileAppearanceCard(profile: MouseProfile) -> some View {
        SurfaceCard {
            Text("Identity & Appearance")
                .font(.headline)

            TextField(
                "Profile name",
                text: Binding(
                    get: { model.profileDraft?.name ?? profile.name },
                    set: { newValue in
                        guard var draft = model.profileDraft else { return }
                        draft.name = newValue
                        model.updateDraft(draft)
                    }
                )
            )
            .textFieldStyle(.roundedBorder)

            VStack(alignment: .leading, spacing: 6) {
                Text("Icon")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 40), spacing: 8)], spacing: 8) {
                    ForEach(ProfileIcon.allCases) { icon in
                        let selected = profile.resolvedIconName == icon.rawValue
                        Button {
                            model.updateProfileAppearance(iconName: icon.rawValue, accentColorName: profile.accentColorName)
                        } label: {
                            Image(systemName: icon.rawValue)
                                .font(.callout)
                                .frame(width: 34, height: 34)
                                .foregroundStyle(selected ? Color.white : Color.primary)
                                .background(
                                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                                        .fill(selected ? accentColor : Color.primary.opacity(0.06))
                                )
                        }
                        .buttonStyle(.plain)
                        .help(icon.displayName)
                        .accessibilityLabel(icon.displayName)
                    }
                }
            }

            VStack(alignment: .leading, spacing: 6) {
                Text("Accent Color")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                HStack(spacing: 10) {
                    ForEach(ProfileAccentColor.allCases) { accent in
                        let selected = profile.resolvedAccentColor == accent
                        Button {
                            model.updateProfileAppearance(iconName: profile.iconName, accentColorName: accent.rawValue)
                        } label: {
                            Circle()
                                .fill(accent.color)
                                .frame(width: 22, height: 22)
                                .overlay(
                                    Circle()
                                        .strokeBorder(Color.white, lineWidth: selected ? 2.5 : 0)
                                        .padding(2)
                                )
                                .overlay(
                                    Circle()
                                        .strokeBorder(selected ? accent.color : Color.primary.opacity(0.18), lineWidth: selected ? 2 : 0.75)
                                        .padding(-2)
                                )
                        }
                        .buttonStyle(.plain)
                        .help(accent.displayName)
                        .accessibilityLabel(accent.displayName)
                    }
                }
            }
        }
    }

    private func perAppSwitchingCard(profile: MouseProfile) -> some View {
        SurfaceCard {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Per-App Automatic Switching")
                        .font(.headline)
                    Text("Automatically activate this profile when any bound app moves to the foreground.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Toggle("Enabled globally", isOn: $model.autoSwitchByApp)
                    .toggleStyle(.switch)
            }

            Divider()

            if profile.associatedAppBundleIDs.isEmpty {
                Text("No apps bound to \"\(profile.name)\" yet.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                VStack(spacing: 6) {
                    ForEach(profile.associatedAppBundleIDs, id: \.self) { bundleID in
                        boundAppRow(bundleID: bundleID, profileID: profile.id)
                    }
                }
            }

            HStack(spacing: 8) {
                Menu {
                    let apps = runningRegularApps()
                    if apps.isEmpty {
                        Text("No other running desktop apps found")
                    } else {
                        ForEach(apps, id: \.bundleID) { item in
                            Button("\(item.name) (\(item.bundleID))") {
                                model.addAssociatedApp(bundleID: item.bundleID, to: profile.id)
                            }
                        }
                    }
                } label: {
                    Label("Add Running App", systemImage: "app.badge.checkmark")
                }
                .controlSize(.small)

                Button {
                    chooseAppForProfile(profileID: profile.id)
                } label: {
                    Label("Choose App…", systemImage: "folder")
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }
        }
    }

    private func boundAppRow(bundleID: String, profileID: UUID) -> some View {
        let appURL = NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleID)
        let appName = appURL.map { FileManager.default.displayName(atPath: $0.path) } ?? bundleID
        let icon: NSImage = appURL.map { NSWorkspace.shared.icon(forFile: $0.path) }
            ?? NSImage(systemSymbolName: "app", accessibilityDescription: nil)
            ?? NSImage()

        return HStack(spacing: 10) {
            Image(nsImage: icon)
                .resizable()
                .frame(width: 22, height: 22)
            VStack(alignment: .leading, spacing: 1) {
                Text(appName)
                    .font(.callout.weight(.medium))
                Text(bundleID)
                    .font(.system(.caption2, design: .monospaced))
                    .foregroundStyle(.secondary)
            }
            Spacer()
            Button {
                model.removeAssociatedApp(bundleID: bundleID, from: profileID)
            } label: {
                Image(systemName: "trash")
                    .foregroundStyle(.secondary)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Remove \(appName)")
        }
        .padding(7)
        .background(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .fill(Color.primary.opacity(0.04))
        )
    }

    private func runningRegularApps() -> [(name: String, bundleID: String)] {
        let ownBundleID = Bundle.main.bundleIdentifier?.lowercased()
        var seen = Set<String>()
        var items: [(name: String, bundleID: String)] = []
        for app in NSWorkspace.shared.runningApplications {
            guard app.activationPolicy == .regular,
                  let bundleID = app.bundleIdentifier,
                  bundleID.lowercased() != ownBundleID else {
                continue
            }
            let key = bundleID.lowercased()
            guard seen.insert(key).inserted else { continue }
            let name = app.localizedName ?? bundleID
            items.append((name: name, bundleID: bundleID))
        }
        return items.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }
    }

    private func chooseAppForProfile(profileID: UUID) {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.application]
        panel.canChooseDirectories = false
        panel.canChooseFiles = true
        panel.allowsMultipleSelection = false
        if panel.runModal() == .OK, let url = panel.url {
            if let bundleID = Bundle(url: url)?.bundleIdentifier {
                model.addAssociatedApp(bundleID: bundleID, to: profileID)
                importStatusIsError = false
                importStatusMessage = nil
            } else {
                importStatusIsError = true
                importStatusMessage = "Selected application has no bundle identifier."
            }
        }
    }

    private func runImportPanel(mode: ProfileImportMode) {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.json]
        panel.canChooseDirectories = false
        panel.canChooseFiles = true
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            let data = try Data(contentsOf: url)
            let result = try model.importProfiles(from: data, mode: mode)
            importStatusIsError = false
            if result.warnings.isEmpty {
                importStatusMessage = "Imported \(result.importedCount) profile(s)."
            } else {
                importStatusMessage = "Imported \(result.importedCount) profile(s). \(result.warnings.joined(separator: " "))"
            }
        } catch {
            importStatusIsError = true
            importStatusMessage = error.localizedDescription
        }
    }

    private func runExportPanel(allProfiles: Bool) {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.json]
        panel.nameFieldStringValue = allProfiles
            ? "razer-viper-profiles.json"
            : "\(model.profileName.replacingOccurrences(of: "/", with: "-")).json"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            let data = allProfiles
                ? try model.exportBundleData()
                : try model.exportSelectedProfileData()
            try data.write(to: url, options: .atomic)
            importStatusIsError = false
            importStatusMessage = "Exported to \(url.lastPathComponent)."
        } catch {
            importStatusIsError = true
            importStatusMessage = error.localizedDescription
        }
    }
}
