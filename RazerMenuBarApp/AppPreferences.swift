import Foundation
import RazerCore

struct AppPreferences: Equatable {
    private enum Keys {
        static let menuBarDisplayMode = "razer.preferences.menuBarDisplayMode"
        static let hudEnabled = "razer.preferences.hudEnabled"
        static let autoSwitchByApp = "razer.preferences.autoSwitchByApp"
        static let showDeveloperDiagnostics = "razer.preferences.showDeveloperDiagnostics"
    }

    var menuBarDisplayMode: MenuBarDisplayMode
    var hudEnabled: Bool
    var autoSwitchByApp: Bool
    var showDeveloperDiagnostics: Bool

    init(
        menuBarDisplayMode: MenuBarDisplayMode = .iconAndBattery,
        hudEnabled: Bool = true,
        autoSwitchByApp: Bool = true,
        showDeveloperDiagnostics: Bool = false
    ) {
        self.menuBarDisplayMode = menuBarDisplayMode
        self.hudEnabled = hudEnabled
        self.autoSwitchByApp = autoSwitchByApp
        self.showDeveloperDiagnostics = showDeveloperDiagnostics
    }

    static func load(from defaults: UserDefaults = .standard) -> AppPreferences {
        let modeRaw = defaults.string(forKey: Keys.menuBarDisplayMode)
        let mode = modeRaw.flatMap(MenuBarDisplayMode.init(rawValue:)) ?? .iconAndBattery
        let hud = defaults.object(forKey: Keys.hudEnabled) as? Bool ?? true
        let autoSwitch = defaults.object(forKey: Keys.autoSwitchByApp) as? Bool ?? true
        let showDev = defaults.object(forKey: Keys.showDeveloperDiagnostics) as? Bool ?? false
        return AppPreferences(
            menuBarDisplayMode: mode,
            hudEnabled: hud,
            autoSwitchByApp: autoSwitch,
            showDeveloperDiagnostics: showDev
        )
    }

    func save(to defaults: UserDefaults = .standard) {
        defaults.set(menuBarDisplayMode.rawValue, forKey: Keys.menuBarDisplayMode)
        defaults.set(hudEnabled, forKey: Keys.hudEnabled)
        defaults.set(autoSwitchByApp, forKey: Keys.autoSwitchByApp)
        defaults.set(showDeveloperDiagnostics, forKey: Keys.showDeveloperDiagnostics)
    }
}
