import Foundation

public enum AppProfileSwitchDecision: Equatable, Sendable {
    case noChange
    case switchTo(profileID: UUID, triggerAppName: String?, isAutoRevert: Bool)
}

public struct AppProfileSwitchCoordinator: Equatable, Sendable {
    public private(set) var baseProfileID: UUID?
    public private(set) var activeAutoProfileID: UUID?

    public init(baseProfileID: UUID? = nil, activeAutoProfileID: UUID? = nil) {
        self.baseProfileID = baseProfileID
        self.activeAutoProfileID = activeAutoProfileID
    }

    public mutating func handleActivatedApp(
        bundleID: String?,
        appName: String?,
        profiles: [MouseProfile],
        currentSelectedProfileID: UUID?,
        autoSwitchEnabled: Bool,
        ownBundleID: String
    ) -> AppProfileSwitchDecision {
        guard autoSwitchEnabled else { return .noChange }
        guard let rawBundleID = bundleID?.trimmingCharacters(in: .whitespacesAndNewlines),
              !rawBundleID.isEmpty else {
            return .noChange
        }

        let normalizedBundleID = rawBundleID.lowercased()
        let normalizedOwnID = ownBundleID.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if !normalizedOwnID.isEmpty && normalizedBundleID == normalizedOwnID {
            return .noChange
        }

        if let matched = profiles.first(where: { profile in
            profile.associatedAppBundleIDs.contains { $0.lowercased() == normalizedBundleID }
        }) {
            if activeAutoProfileID == nil {
                baseProfileID = currentSelectedProfileID
            }
            activeAutoProfileID = matched.id
            guard matched.id != currentSelectedProfileID else {
                return .noChange
            }
            return .switchTo(profileID: matched.id, triggerAppName: appName, isAutoRevert: false)
        }

        guard activeAutoProfileID != nil else {
            return .noChange
        }
        activeAutoProfileID = nil
        guard let baseID = baseProfileID,
              profiles.contains(where: { $0.id == baseID }),
              baseID != currentSelectedProfileID else {
            return .noChange
        }
        return .switchTo(profileID: baseID, triggerAppName: nil, isAutoRevert: true)
    }

    public mutating func recordManualSelection(profileID: UUID) {
        activeAutoProfileID = nil
        baseProfileID = profileID
    }

    public mutating func handleProfileDeleted(profileID: UUID) {
        if baseProfileID == profileID {
            baseProfileID = nil
        }
        if activeAutoProfileID == profileID {
            activeAutoProfileID = nil
        }
    }
}
