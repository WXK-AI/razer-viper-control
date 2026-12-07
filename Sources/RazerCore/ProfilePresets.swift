import Foundation

public struct ProfilePreset: Identifiable, Equatable, Sendable {
    public let id: String
    public let name: String
    public let subtitle: String
    public let icon: ProfileIcon
    public let accentColor: ProfileAccentColor
    public let dpiStages: [Int]
    public let activeStage: Int
    public let pollingRateHz: Int
    public let buttonMappings: [PhysicalControl: ButtonAction]
    public let wheelSettings: WheelSettings

    public init(
        id: String,
        name: String,
        subtitle: String,
        icon: ProfileIcon,
        accentColor: ProfileAccentColor,
        dpiStages: [Int],
        activeStage: Int,
        pollingRateHz: Int,
        buttonMappings: [PhysicalControl: ButtonAction] = PhysicalControl.defaultButtonMappings(),
        wheelSettings: WheelSettings = .default
    ) {
        self.id = id
        self.name = name
        self.subtitle = subtitle
        self.icon = icon
        self.accentColor = accentColor
        self.dpiStages = dpiStages
        self.activeStage = activeStage
        self.pollingRateHz = pollingRateHz
        self.buttonMappings = buttonMappings
        self.wheelSettings = wheelSettings
    }

    /// Always initializes `remapperEnabled = false` so presets never silently arm software remapping.
    public func makeProfile() -> MouseProfile {
        MouseProfile(
            name: name,
            dpiStages: dpiStages,
            activeStage: activeStage,
            pollingRateHz: pollingRateHz,
            autoReapplyEnabled: true,
            buttonMappings: buttonMappings,
            wheelSettings: wheelSettings,
            remapperEnabled: false,
            iconName: icon.rawValue,
            accentColorName: accentColor.rawValue
        )
    }

    public static let all: [ProfilePreset] = {
        let backShortcut = ShortcutPreset.macOSPresets.first(where: { $0.id == "back" })?.shortcut
            ?? KeyboardShortcut(keyCode: 33, modifierFlags: 0x0010_0000)
        let forwardShortcut = ShortcutPreset.macOSPresets.first(where: { $0.id == "forward" })?.shortcut
            ?? KeyboardShortcut(keyCode: 30, modifierFlags: 0x0010_0000)

        var productivityMappings = PhysicalControl.defaultButtonMappings()
        productivityMappings[.sideButton1] = .keyboardShortcut(backShortcut)
        productivityMappings[.sideButton2] = .keyboardShortcut(forwardShortcut)

        return [
            ProfilePreset(
                id: "competitive-fps",
                name: "Competitive FPS",
                subtitle: "Low-latency 1000 Hz • 400 / 800 / 1600 DPI",
                icon: .scope,
                accentColor: .emerald,
                dpiStages: [400, 800, 1600],
                activeStage: 2,
                pollingRateHz: 1000
            ),
            ProfilePreset(
                id: "macos-productivity",
                name: "macOS Productivity",
                subtitle: "500 Hz • 800–3200 DPI • Side buttons Back/Forward",
                icon: .desktop,
                accentColor: .blue,
                dpiStages: [800, 1600, 2400, 3200],
                activeStage: 2,
                pollingRateHz: 500,
                buttonMappings: productivityMappings
            ),
            ProfilePreset(
                id: "creative-precision",
                name: "Creative & Precision",
                subtitle: "1000 Hz • Fine 400 / 800 / 1200 / 2400 DPI",
                icon: .paintbrush,
                accentColor: .purple,
                dpiStages: [400, 800, 1200, 2400],
                activeStage: 3,
                pollingRateHz: 1000
            ),
            ProfilePreset(
                id: "travel-battery-saver",
                name: "Travel / Battery Saver",
                subtitle: "125 Hz extended battery • 800 / 1600 DPI",
                icon: .battery,
                accentColor: .teal,
                dpiStages: [800, 1600],
                activeStage: 2,
                pollingRateHz: 125
            )
        ]
    }()
}
