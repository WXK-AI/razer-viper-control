import XCTest
@testable import RazerCore

final class AppProfileSwitchCoordinatorTests: XCTestCase {
    private func makeProfile(name: String, apps: [String] = []) -> MouseProfile {
        MouseProfile(
            name: name,
            dpiStages: [800, 1600],
            activeStage: 1,
            pollingRateHz: 1000,
            associatedAppBundleIDs: apps
        )
    }

    func testSwitchesOnMatchedAppAndRevertsWhenUnmatchedAppActivates() {
        let defaultProfile = makeProfile(name: "Default")
        let gameProfile = makeProfile(name: "FPS", apps: ["com.valvesoftware.cs2"])
        let profiles = [defaultProfile, gameProfile]
        var coordinator = AppProfileSwitchCoordinator()
        coordinator.recordManualSelection(profileID: defaultProfile.id)

        // Case-insensitive match triggers auto-switch
        let matchDecision = coordinator.handleActivatedApp(
            bundleID: "COM.VALVESOFTWARE.CS2",
            appName: "Counter-Strike 2",
            profiles: profiles,
            currentSelectedProfileID: defaultProfile.id,
            autoSwitchEnabled: true,
            ownBundleID: "com.razermenubar.RazerMenuBarApp"
        )
        XCTAssertEqual(
            matchDecision,
            .switchTo(profileID: gameProfile.id, triggerAppName: "Counter-Strike 2", isAutoRevert: false)
        )

        // Unmatched app reverts back to base profile
        let revertDecision = coordinator.handleActivatedApp(
            bundleID: "com.apple.Safari",
            appName: "Safari",
            profiles: profiles,
            currentSelectedProfileID: gameProfile.id,
            autoSwitchEnabled: true,
            ownBundleID: "com.razermenubar.RazerMenuBarApp"
        )
        XCTAssertEqual(
            revertDecision,
            .switchTo(profileID: defaultProfile.id, triggerAppName: nil, isAutoRevert: true)
        )
    }

    func testIgnoresOwnBundleIDAndDisabledAutoSwitch() {
        let base = makeProfile(name: "Base")
        let editor = makeProfile(name: "Xcode", apps: ["com.apple.dt.Xcode"])
        var coordinator = AppProfileSwitchCoordinator()

        let ownDecision = coordinator.handleActivatedApp(
            bundleID: "com.razermenubar.RazerMenuBarApp",
            appName: "Razer Viper Control",
            profiles: [base, editor],
            currentSelectedProfileID: base.id,
            autoSwitchEnabled: true,
            ownBundleID: "com.razermenubar.RazerMenuBarApp"
        )
        XCTAssertEqual(ownDecision, .noChange)

        let disabledDecision = coordinator.handleActivatedApp(
            bundleID: "com.apple.dt.Xcode",
            appName: "Xcode",
            profiles: [base, editor],
            currentSelectedProfileID: base.id,
            autoSwitchEnabled: false,
            ownBundleID: "com.razermenubar.RazerMenuBarApp"
        )
        XCTAssertEqual(disabledDecision, .noChange)
    }

    func testManualSelectionCancelsPendingAutoRevertAndDeletionClearsReferences() {
        let base = makeProfile(name: "Base")
        let browser = makeProfile(name: "Browser", apps: ["com.apple.Safari"])
        let profiles = [base, browser]
        var coordinator = AppProfileSwitchCoordinator()

        _ = coordinator.handleActivatedApp(
            bundleID: "com.apple.Safari",
            appName: "Safari",
            profiles: profiles,
            currentSelectedProfileID: base.id,
            autoSwitchEnabled: true,
            ownBundleID: "com.razermenubar.RazerMenuBarApp"
        )

        coordinator.recordManualSelection(profileID: browser.id)
        let afterManual = coordinator.handleActivatedApp(
            bundleID: "com.apple.TextEdit",
            appName: "TextEdit",
            profiles: profiles,
            currentSelectedProfileID: browser.id,
            autoSwitchEnabled: true,
            ownBundleID: "com.razermenubar.RazerMenuBarApp"
        )
        XCTAssertEqual(afterManual, .noChange)

        coordinator.handleProfileDeleted(profileID: browser.id)
        XCTAssertNil(coordinator.baseProfileID)
        XCTAssertNil(coordinator.activeAutoProfileID)
    }
}
