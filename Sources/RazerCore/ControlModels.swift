import Foundation

// MARK: - Physical controls

public enum PhysicalControl: String, Codable, CaseIterable, Sendable, Hashable, Identifiable {
    case leftClick
    case rightClick
    case middleClick
    case sideButton1
    case sideButton2
    case dpiButton
    case wheelUp
    case wheelDown
    case wheelClick

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .leftClick: return "Left Click"
        case .rightClick: return "Right Click"
        case .middleClick: return "Middle Click"
        case .sideButton1: return "Side Button 1"
        case .sideButton2: return "Side Button 2"
        case .dpiButton: return "DPI / Top Button"
        case .wheelUp: return "Wheel Up"
        case .wheelDown: return "Wheel Down"
        case .wheelClick: return "Wheel Click"
        }
    }

    public static func defaultButtonMappings() -> [PhysicalControl: ButtonAction] {
        Dictionary(uniqueKeysWithValues: assignableControls.map { ($0, .passthrough) })
    }

    /// Controls shown in the Buttons UI. `.middleClick` is omitted because it shares
    /// physical button 2 with `.wheelClick`; legacy `.middleClick` mappings still resolve.
    public static var assignableControls: [PhysicalControl] {
        allCases.filter { $0 != .middleClick }
    }
}

public enum MouseButtonTarget: String, Codable, CaseIterable, Sendable, Hashable {
    case left
    case right
    case middle
    case side1
    case side2

    public var displayName: String {
        switch self {
        case .left: return "Left Click"
        case .right: return "Right Click"
        case .middle: return "Middle Click"
        case .side1: return "Side Button 1"
        case .side2: return "Side Button 2"
        }
    }
}

// MARK: - Button actions

public enum ButtonAction: Codable, Equatable, Sendable, Hashable {
    case passthrough
    case disabled
    case mouseButton(MouseButtonTarget)
    case keyboardShortcut(KeyboardShortcut)
    case nextDPIStage
    case previousDPIStage
    case nextProfile
    case previousProfile
    case openApp(String)
    case openURL(String)

    public var displayName: String {
        switch self {
        case .passthrough: return "Default (passthrough)"
        case .disabled: return "Disabled"
        case let .mouseButton(target): return "Mouse: \(target.displayName)"
        case let .keyboardShortcut(shortcut): return "Shortcut: \(shortcut.displayName)"
        case .nextDPIStage: return "Next DPI Stage"
        case .previousDPIStage: return "Previous DPI Stage"
        case .nextProfile: return "Next Profile"
        case .previousProfile: return "Previous Profile"
        case let .openApp(path): return "Open App: \(URL(fileURLWithPath: path).lastPathComponent)"
        case let .openURL(url): return "Open URL: \(url)"
        }
    }
}

public struct KeyboardShortcut: Codable, Equatable, Sendable, Hashable {
    public var keyCode: UInt16
    public var modifierFlags: UInt64

    public init(keyCode: UInt16, modifierFlags: UInt64) {
        self.keyCode = keyCode
        self.modifierFlags = modifierFlags
    }

    public static let emergencyPause = KeyboardShortcut(
        keyCode: 15,
        modifierFlags: 0x001C_0000 // control + option + command
    )

    public var displayName: String {
        var parts: [String] = []
        if modifierFlags & 0x0004_0000 != 0 { parts.append("⌃") }
        if modifierFlags & 0x0008_0000 != 0 { parts.append("⌥") }
        if modifierFlags & 0x0002_0000 != 0 { parts.append("⇧") }
        if modifierFlags & 0x0010_0000 != 0 { parts.append("⌘") }
        parts.append(KeyCodeNames.name(for: keyCode))
        return parts.joined()
    }
}

public enum KeyCodeNames {
    public static func name(for keyCode: UInt16) -> String {
        switch keyCode {
        // Letters (US ANSI)
        case 0: return "A"
        case 1: return "S"
        case 2: return "D"
        case 3: return "F"
        case 4: return "H"
        case 5: return "G"
        case 6: return "Z"
        case 7: return "X"
        case 8: return "C"
        case 9: return "V"
        case 11: return "B"
        case 12: return "Q"
        case 13: return "W"
        case 14: return "E"
        case 15: return "R"
        case 16: return "Y"
        case 17: return "T"
        case 31: return "O"
        case 32: return "U"
        case 34: return "I"
        case 35: return "P"
        case 37: return "L"
        case 38: return "J"
        case 40: return "K"
        case 45: return "N"
        case 46: return "M"

        // Digits
        case 18: return "1"
        case 19: return "2"
        case 20: return "3"
        case 21: return "4"
        case 23: return "5"
        case 22: return "6"
        case 26: return "7"
        case 28: return "8"
        case 25: return "9"
        case 29: return "0"

        // Punctuation & symbols
        case 24: return "="
        case 27: return "-"
        case 30: return "]"
        case 33: return "["
        case 39: return "'"
        case 41: return ";"
        case 42: return "\\"
        case 43: return ","
        case 44: return "/"
        case 47: return "."
        case 50: return "`"

        // Navigation & editing
        case 36: return "Return"
        case 48: return "Tab"
        case 49: return "Space"
        case 51: return "Delete"
        case 53: return "Escape"
        case 115: return "Home"
        case 116: return "Page Up"
        case 117: return "Forward Delete"
        case 119: return "End"
        case 121: return "Page Down"
        case 123: return "←"
        case 124: return "→"
        case 125: return "↓"
        case 126: return "↑"

        // Function keys
        case 122: return "F1"
        case 120: return "F2"
        case 99: return "F3"
        case 118: return "F4"
        case 96: return "F5"
        case 97: return "F6"
        case 98: return "F7"
        case 100: return "F8"
        case 101: return "F9"
        case 109: return "F10"
        case 103: return "F11"
        case 111: return "F12"
        case 105: return "F13"
        case 107: return "F14"
        case 113: return "F15"
        case 106: return "F16"
        case 64: return "F17"
        case 79: return "F18"
        case 80: return "F19"
        case 90: return "F20"

        // Numpad
        case 65: return "Num ."
        case 67: return "Num *"
        case 69: return "Num +"
        case 71: return "Num Clear"
        case 75: return "Num /"
        case 76: return "Num Enter"
        case 78: return "Num -"
        case 81: return "Num ="
        case 82: return "Num 0"
        case 83: return "Num 1"
        case 84: return "Num 2"
        case 85: return "Num 3"
        case 86: return "Num 4"
        case 87: return "Num 5"
        case 88: return "Num 6"
        case 89: return "Num 7"
        case 91: return "Num 8"
        case 92: return "Num 9"

        default: return "Key \(keyCode)"
        }
    }
}

public struct ShortcutPreset: Identifiable, Equatable, Sendable {
    public let id: String
    public let title: String
    public let category: String
    public let shortcut: KeyboardShortcut

    public init(id: String, title: String, category: String, shortcut: KeyboardShortcut) {
        self.id = id
        self.title = title
        self.category = category
        self.shortcut = shortcut
    }

    private static let cmd: UInt64 = 0x0010_0000
    private static let ctrl: UInt64 = 0x0004_0000
    private static let shift: UInt64 = 0x0002_0000

    public static let macOSPresets: [ShortcutPreset] = [
        ShortcutPreset(id: "back", title: "Back", category: "Browser & Finder", shortcut: KeyboardShortcut(keyCode: 33, modifierFlags: cmd)),
        ShortcutPreset(id: "forward", title: "Forward", category: "Browser & Finder", shortcut: KeyboardShortcut(keyCode: 30, modifierFlags: cmd)),
        ShortcutPreset(id: "copy", title: "Copy", category: "Editing", shortcut: KeyboardShortcut(keyCode: 8, modifierFlags: cmd)),
        ShortcutPreset(id: "paste", title: "Paste", category: "Editing", shortcut: KeyboardShortcut(keyCode: 9, modifierFlags: cmd)),
        ShortcutPreset(id: "undo", title: "Undo", category: "Editing", shortcut: KeyboardShortcut(keyCode: 6, modifierFlags: cmd)),
        ShortcutPreset(id: "redo", title: "Redo", category: "Editing", shortcut: KeyboardShortcut(keyCode: 6, modifierFlags: shift | cmd)),
        ShortcutPreset(id: "closeTab", title: "Close Tab", category: "Browser & Finder", shortcut: KeyboardShortcut(keyCode: 13, modifierFlags: cmd)),
        ShortcutPreset(id: "newTab", title: "New Tab", category: "Browser & Finder", shortcut: KeyboardShortcut(keyCode: 17, modifierFlags: cmd)),
        ShortcutPreset(id: "missionControl", title: "Mission Control", category: "Window & Spaces", shortcut: KeyboardShortcut(keyCode: 126, modifierFlags: ctrl)),
        ShortcutPreset(id: "appExpose", title: "App Exposé", category: "Window & Spaces", shortcut: KeyboardShortcut(keyCode: 125, modifierFlags: ctrl)),
        ShortcutPreset(id: "spaceLeft", title: "Space Left", category: "Window & Spaces", shortcut: KeyboardShortcut(keyCode: 123, modifierFlags: ctrl)),
        ShortcutPreset(id: "spaceRight", title: "Space Right", category: "Window & Spaces", shortcut: KeyboardShortcut(keyCode: 124, modifierFlags: ctrl)),
        ShortcutPreset(id: "spotlight", title: "Spotlight", category: "System", shortcut: KeyboardShortcut(keyCode: 49, modifierFlags: cmd)),
        ShortcutPreset(id: "screenshot", title: "Screenshot", category: "System", shortcut: KeyboardShortcut(keyCode: 21, modifierFlags: shift | cmd))
    ]
}

public enum ProfileAccentColor: String, Codable, CaseIterable, Sendable, Identifiable {
    case emerald
    case blue
    case indigo
    case purple
    case pink
    case orange
    case amber
    case teal
    case graphite

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .emerald: return "Razer Emerald"
        case .blue: return "Blue"
        case .indigo: return "Indigo"
        case .purple: return "Purple"
        case .pink: return "Pink"
        case .orange: return "Orange"
        case .amber: return "Amber"
        case .teal: return "Teal"
        case .graphite: return "Graphite"
        }
    }
}

public enum ProfileIcon: String, Codable, CaseIterable, Sendable, Identifiable {
    case mouse = "computermouse.fill"
    case gamecontroller = "gamecontroller.fill"
    case scope = "scope"
    case bolt = "bolt.fill"
    case desktop = "desktopcomputer"
    case hammer = "hammer.fill"
    case paintbrush = "paintbrush.fill"
    case sparkles = "sparkles"
    case battery = "battery.100"
    case waveform = "waveform.path.ecg"
    case keyboard = "keyboard"
    case globe = "globe"

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .mouse: return "Mouse"
        case .gamecontroller: return "Gaming"
        case .scope: return "Precision"
        case .bolt: return "Performance"
        case .desktop: return "Desktop"
        case .hammer: return "Developer"
        case .paintbrush: return "Creative"
        case .sparkles: return "Custom"
        case .battery: return "Battery Saver"
        case .waveform: return "Telemetry"
        case .keyboard: return "Shortcuts"
        case .globe: return "Browser"
        }
    }
}

// MARK: - Wheel settings

public enum ScrollDirection: String, Codable, CaseIterable, Sendable {
    case normal
    case inverted

    public var displayName: String {
        switch self {
        case .normal: return "Normal"
        case .inverted: return "Inverted"
        }
    }
}

public enum ScrollWheelMode: UInt8, Codable, CaseIterable, Sendable {
    case tactile = 0
    case freeSpin = 1

    public var displayName: String {
        switch self {
        case .tactile: return "Tactile"
        case .freeSpin: return "Free Spin"
        }
    }
}

public struct HardwareWheelSettings: Codable, Equatable, Sendable {
    public var scrollMode: ScrollWheelMode?
    public var accelerationEnabled: Bool?
    public var smartReelEnabled: Bool?

    public init(
        scrollMode: ScrollWheelMode? = nil,
        accelerationEnabled: Bool? = nil,
        smartReelEnabled: Bool? = nil
    ) {
        self.scrollMode = scrollMode
        self.accelerationEnabled = accelerationEnabled
        self.smartReelEnabled = smartReelEnabled
    }
}

public enum HorizontalScrollModifier: String, Codable, CaseIterable, Sendable {
    case none
    case shift

    public var displayName: String {
        switch self {
        case .none: return "None"
        case .shift: return "Hold Shift"
        }
    }
}

public struct SoftwareWheelSettings: Codable, Equatable, Sendable {
    private enum CodingKeys: String, CodingKey {
        case scrollDirection, verticalSpeedMultiplier, horizontalScrollModifier
        case wheelUpAction, wheelDownAction
    }

    public static let minimumSpeedMultiplier: Double = 0.25
    public static let maximumSpeedMultiplier: Double = 3.0
    public static let defaultSpeedMultiplier: Double = 1.0

    public var scrollDirection: ScrollDirection
    public var verticalSpeedMultiplier: Double
    public var horizontalScrollModifier: HorizontalScrollModifier
    public var wheelUpAction: ButtonAction?
    public var wheelDownAction: ButtonAction?

    public init(
        scrollDirection: ScrollDirection = .normal,
        verticalSpeedMultiplier: Double = defaultSpeedMultiplier,
        horizontalScrollModifier: HorizontalScrollModifier = .shift,
        wheelUpAction: ButtonAction? = nil,
        wheelDownAction: ButtonAction? = nil
    ) {
        self.scrollDirection = scrollDirection
        self.verticalSpeedMultiplier = Self.sanitizedSpeedMultiplier(verticalSpeedMultiplier)
        self.horizontalScrollModifier = horizontalScrollModifier
        self.wheelUpAction = wheelUpAction
        self.wheelDownAction = wheelDownAction
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        scrollDirection = try container.decodeIfPresent(ScrollDirection.self, forKey: .scrollDirection) ?? .normal
        let rawMultiplier = try container.decodeIfPresent(Double.self, forKey: .verticalSpeedMultiplier)
            ?? Self.defaultSpeedMultiplier
        verticalSpeedMultiplier = Self.sanitizedSpeedMultiplier(rawMultiplier)
        horizontalScrollModifier = try container.decodeIfPresent(
            HorizontalScrollModifier.self,
            forKey: .horizontalScrollModifier
        ) ?? .shift
        wheelUpAction = try container.decodeIfPresent(ButtonAction.self, forKey: .wheelUpAction)
        wheelDownAction = try container.decodeIfPresent(ButtonAction.self, forKey: .wheelDownAction)
    }

    public static let `default` = SoftwareWheelSettings()

    /// Clamps finite multipliers into the supported range; non-finite values become the default.
    public static func sanitizedSpeedMultiplier(_ raw: Double) -> Double {
        guard raw.isFinite else { return defaultSpeedMultiplier }
        return min(max(raw, minimumSpeedMultiplier), maximumSpeedMultiplier)
    }
}

public struct WheelSettings: Codable, Equatable, Sendable {
    public var hardware: HardwareWheelSettings
    public var software: SoftwareWheelSettings

    public init(hardware: HardwareWheelSettings = HardwareWheelSettings(), software: SoftwareWheelSettings = .default) {
        self.hardware = hardware
        self.software = software
    }

    public static let `default` = WheelSettings()
}

// MARK: - Hardware capability

public enum CapabilityResult: Equatable, Sendable {
    case supported
    case notSupported
    case unknown

    public var displayName: String {
        switch self {
        case .supported: return "Supported"
        case .notSupported: return "Not supported on this device"
        case .unknown: return "Unknown (probe error)"
        }
    }
}

public struct WheelHardwareCapability: Equatable, Sendable {
    public var scrollMode: CapabilityResult
    public var acceleration: CapabilityResult
    public var smartReel: CapabilityResult

    public init(
        scrollMode: CapabilityResult = .unknown,
        acceleration: CapabilityResult = .unknown,
        smartReel: CapabilityResult = .unknown
    ) {
        self.scrollMode = scrollMode
        self.acceleration = acceleration
        self.smartReel = smartReel
    }
}

// MARK: - Validation

public enum ButtonMappingWarning: Equatable, Sendable {
    case primaryClickUnavailable

    public var message: String {
        switch self {
        case .primaryClickUnavailable:
            return "A primary click is unavailable. Keep at least one left-click and one right-click action, or use the emergency shortcut (⌃⌥⌘R) to pause the remapper."
        }
    }
}

public enum ProfileMappingValidator {
    public static func warnings(for profile: MouseProfile) -> [ButtonMappingWarning] {
        var warnings: [ButtonMappingWarning] = []
        let mappings = profile.buttonMappings
        let hasLeftClick = PhysicalControl.allCases.contains { control in
            emits(.left, from: control, action: mappings[control] ?? .passthrough)
        }
        let hasRightClick = PhysicalControl.allCases.contains { control in
            emits(.right, from: control, action: mappings[control] ?? .passthrough)
        }
        if !hasLeftClick || !hasRightClick {
            warnings.append(.primaryClickUnavailable)
        }
        return warnings
    }

    private static func emits(_ target: MouseButtonTarget, from control: PhysicalControl, action: ButtonAction) -> Bool {
        switch action {
        case .passthrough:
            return (control == .leftClick && target == .left) || (control == .rightClick && target == .right)
        case let .mouseButton(mappedTarget):
            return mappedTarget == target
        default:
            return false
        }
    }
}
