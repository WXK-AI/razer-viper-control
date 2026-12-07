import XCTest
@testable import RazerCore

final class ProfilePortabilityTests: XCTestCase {
    func testExportAndMergeImportDeduplicatesUUIDsAndDisablesRemapper() throws {
        let sharedID = UUID()
        let existingProfile = MouseProfile(
            id: sharedID,
            name: "Existing",
            dpiStages: [800],
            activeStage: 1,
            pollingRateHz: 1000
        )
        let existingBundle = ProfileBundle(selectedProfileID: sharedID, profiles: [existingProfile])

        var importedProfile = MouseProfile(
            id: sharedID,
            name: "Imported FPS",
            dpiStages: [400, 800, 1600],
            activeStage: 2,
            pollingRateHz: 1000,
            buttonMappings: [.middleClick: .mouseButton(.right)],
            remapperEnabled: true,
            dpiStagesY: [400, 1000, 1600],
            associatedAppBundleIDs: ["com.example.game"],
            iconName: ProfileIcon.scope.rawValue,
            accentColorName: ProfileAccentColor.blue.rawValue
        )
        importedProfile.buttonMappings[.sideButton1] = .nextDPIStage

        let exportedData = try ProfilePortability.exportProfileData(importedProfile)
        let result = try ProfilePortability.importBundle(
            from: exportedData,
            into: existingBundle,
            mode: .merge
        )

        XCTAssertEqual(result.importedCount, 1)
        XCTAssertEqual(result.bundle.profiles.count, 2)
        XCTAssertNotEqual(result.bundle.profiles[0].id, result.bundle.profiles[1].id)
        XCTAssertFalse(result.bundle.profiles[1].remapperEnabled)
        XCTAssertNil(result.bundle.profiles[1].buttonMappings[.middleClick])
        XCTAssertEqual(result.bundle.profiles[1].buttonMappings[.wheelClick], .mouseButton(.right))
        XCTAssertEqual(result.bundle.profiles[1].dpiStagesY, [400, 1000, 1600])
        XCTAssertFalse(result.warnings.isEmpty)
    }

    func testReplaceModeReplacesExistingProfiles() throws {
        let existing = ProfileBundle(
            profiles: [MouseProfile(name: "Old", dpiStages: [800], activeStage: 1, pollingRateHz: 1000)]
        )
        let replacement = ProfileBundle(
            profiles: [
                MouseProfile(name: "New 1", dpiStages: [400, 800], activeStage: 1, pollingRateHz: 500),
                MouseProfile(name: "New 2", dpiStages: [1600], activeStage: 1, pollingRateHz: 1000)
            ]
        )
        let data = try ProfilePortability.exportBundleData(replacement)
        let result = try ProfilePortability.importBundle(from: data, into: existing, mode: .replaceAll)

        XCTAssertEqual(result.importedCount, 2)
        XCTAssertEqual(result.bundle.profiles.map(\.name), ["New 1", "New 2"])
    }

    func testRejectsOversizedAndFutureSchemaAndExceedingMaxProfiles() throws {
        let existing = ProfileBundle(
            profiles: [MouseProfile(name: "Base", dpiStages: [800], activeStage: 1, pollingRateHz: 1000)]
        )

        let oversized = Data(repeating: 0x20, count: ProfileSafetyLimits.maximumFileBytes + 1)
        XCTAssertThrowsError(try ProfilePortability.importBundle(from: oversized, into: existing, mode: .merge)) { error in
            guard case ProfilePortabilityError.fileTooLarge = error else {
                return XCTFail("Expected fileTooLarge, got \(error)")
            }
        }

        let future = ProfileBundle(
            profiles: [MouseProfile(name: "Future", dpiStages: [800], activeStage: 1, pollingRateHz: 1000)],
            schemaVersion: ProfileBundle.currentSchemaVersion + 1
        )
        let futureData = try JSONEncoder().encode(future)
        XCTAssertThrowsError(try ProfilePortability.importBundle(from: futureData, into: existing, mode: .merge)) { error in
            XCTAssertEqual(error as? ProfilePortabilityError, .unsupportedSchemaVersion(ProfileBundle.currentSchemaVersion + 1))
        }

        let fullExisting = ProfileBundle(
            profiles: (0..<ProfileSafetyLimits.maximumProfiles).map {
                MouseProfile(name: "P\($0)", dpiStages: [800], activeStage: 1, pollingRateHz: 1000)
            }
        )
        let oneMoreData = try ProfilePortability.exportProfileData(
            MouseProfile(name: "Extra", dpiStages: [800], activeStage: 1, pollingRateHz: 1000)
        )
        XCTAssertThrowsError(try ProfilePortability.importBundle(from: oneMoreData, into: fullExisting, mode: .merge)) { error in
            guard case ProfilePortabilityError.exceedsMaximumProfiles = error else {
                return XCTFail("Expected exceedsMaximumProfiles, got \(error)")
            }
        }
    }
}
