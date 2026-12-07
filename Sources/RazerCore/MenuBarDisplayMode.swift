import Foundation

public enum MenuBarDisplayMode: String, Codable, CaseIterable, Sendable, Identifiable {
    case iconAndBattery
    case iconBatteryAndDPI
    case iconAndProfile
    case iconOnly

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .iconAndBattery:
            return "Icon + Battery"
        case .iconBatteryAndDPI:
            return "Icon + Battery + DPI"
        case .iconAndProfile:
            return "Icon + Profile"
        case .iconOnly:
            return "Icon Only"
        }
    }

    public var examplePreview: String {
        switch self {
        case .iconAndBattery:
            return "84%"
        case .iconBatteryAndDPI:
            return "84% • 1600"
        case .iconAndProfile:
            return "FPS • 84%"
        case .iconOnly:
            return "Compact icon"
        }
    }
}

public enum MenuBarStatusFormatter {
    public static let maxProfileNameCharacters = 14

    public static func labelText(
        mode: MenuBarDisplayMode,
        status: MenuStatusPresentation,
        activeDPI: Int,
        profileName: String
    ) -> String? {
        guard status.isConnected else {
            return nil
        }

        let batteryText = status.statusItemBatteryText

        switch mode {
        case .iconOnly:
            return nil
        case .iconAndBattery:
            return batteryText
        case .iconBatteryAndDPI:
            var parts: [String] = []
            if let batteryText {
                parts.append(batteryText)
            }
            if activeDPI > 0 {
                parts.append("\(activeDPI)")
            }
            return parts.isEmpty ? nil : parts.joined(separator: " • ")
        case .iconAndProfile:
            let truncated = truncatedProfileName(profileName)
            var parts: [String] = []
            if !truncated.isEmpty {
                parts.append(truncated)
            }
            if let batteryText {
                parts.append(batteryText)
            }
            return parts.isEmpty ? nil : parts.joined(separator: " • ")
        }
    }

    public static func truncatedProfileName(_ raw: String) -> String {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, trimmed != "—" else { return "" }
        if trimmed.count <= maxProfileNameCharacters {
            return trimmed
        }
        return String(trimmed.prefix(maxProfileNameCharacters)) + "…"
    }
}
