import XCTest
@testable import RazerCore

final class IndependentXYDPITests: XCTestCase {
    func testReportEncodesAndDecodesIndependentXYDPIStages() throws {
        let report = try RazerReport.setDPIStages(
            activeStage: 2,
            stages: [(x: 800, y: 1200), (x: 1600, y: 2400)]
        )
        let decoded = try report.decodeDPIStages()

        XCTAssertEqual(decoded.activeStage, 2)
        XCTAssertEqual(decoded.stages.count, 2)
        XCTAssertEqual(decoded.stages[0].x, 800)
        XCTAssertEqual(decoded.stages[0].y, 1200)
        XCTAssertEqual(decoded.stages[1].x, 1600)
        XCTAssertEqual(decoded.stages[1].y, 2400)
    }

    func testProfileValidatorRejectsMismatchedYCountAndOutOfRangeY() {
        XCTAssertThrowsError(
            try ProfileValidator.validateStagesXY(stagesX: [800, 1600], stagesY: [800], activeStage: 1)
        ) { error in
            XCTAssertEqual(error as? RazerValidationError, .mismatchedDPIStagesY(expected: 2, actual: 1))
        }

        XCTAssertThrowsError(
            try ProfileValidator.validateStagesXY(stagesX: [800], stagesY: [50_000], activeStage: 1)
        ) { error in
            XCTAssertEqual(error as? RazerValidationError, .invalidDPI(50_000))
        }
    }

    func testProfileDraftValidatesAndAppliesIndependentXYDPI() throws {
        var draft = ProfileDraft(
            name: "XY",
            stageTexts: ["800", "1600"],
            activeStage: 2,
            pollingRateHz: 1000,
            independentXYEnabled: true,
            stageYTexts: ["1000", "bad"]
        )
        XCTAssertFalse(draft.isValid)
        XCTAssertNotNil(draft.stageYErrors[1])

        draft.stageYTexts[1] = "2000"
        XCTAssertTrue(draft.isValid)

        let base = MouseProfile(name: "XY", dpiStages: [800, 1600], activeStage: 2, pollingRateHz: 1000)
        let updated = try draft.applying(to: base)
        XCTAssertEqual(updated.dpiStages, [800, 1600])
        XCTAssertEqual(updated.dpiStagesY, [1000, 2000])
        XCTAssertEqual(updated.activeDPI, 1600)
        XCTAssertEqual(updated.activeDPIY, 2000)
        XCTAssertTrue(updated.hasIndependentXYDPI)
    }

    func testHardwarePendingDetectorReportsPendingFields() {
        var profile = MouseProfile(name: "Sync", dpiStages: [800, 1600], activeStage: 1, pollingRateHz: 1000)
        let baseline = HardwareProfileSettings(profile: profile)
        XCTAssertTrue(HardwarePendingDetector.pendingFields(profile: profile, lastApplied: baseline).isEmpty)

        profile.dpiStagesY = [1000, 2000]
        profile.pollingRateHz = 500
        let pending = HardwarePendingDetector.pendingFields(profile: profile, lastApplied: baseline)
        XCTAssertEqual(pending, [.dpiStages, .dpi, .pollingRate])
    }

    func testApplierUsesXYMethodsWhenIndependentXYEnabled() throws {
        let spy = XYApplierSpyClient(
            state: DeviceState(
                dpiX: 800,
                dpiY: 800,
                activeDPIStage: 1,
                dpiStages: [800, 1600],
                dpiStagesY: [800, 1600],
                pollingRateHz: 1000
            )
        )
        let target = MouseProfile(
            name: "XY Apply",
            dpiStages: [800, 1600],
            activeStage: 2,
            pollingRateHz: 1000,
            dpiStagesY: [1200, 2400]
        )

        let result = try HardwareProfileApplier.apply(
            target: target,
            using: spy,
            capability: WheelHardwareCapability()
        )
        XCTAssertEqual(result, .verified)
        XCTAssertEqual(spy.xyStagesCalls, 1)
        XCTAssertEqual(spy.xyDPICalls, 1)
        XCTAssertEqual(spy.singleStagesCalls, 0)
        XCTAssertEqual(spy.singleDPICalls, 0)
    }
}

private final class XYApplierSpyClient: HardwareProfileApplying {
    var state: DeviceState
    private(set) var singleStagesCalls = 0
    private(set) var xyStagesCalls = 0
    private(set) var singleDPICalls = 0
    private(set) var xyDPICalls = 0

    init(state: DeviceState) {
        self.state = state
    }

    func readState() throws -> DeviceState {
        state
    }

    func readWheelHardwareState(capability: WheelHardwareCapability) -> HardwareWheelSettings {
        HardwareWheelSettings()
    }

    func setDPIStages(activeStage: Int, stages: [Int]) throws {
        singleStagesCalls += 1
        state.activeDPIStage = activeStage
        state.dpiStages = stages
        state.dpiStagesY = stages
    }

    func setDPIStages(activeStage: Int, stagesX: [Int], stagesY: [Int]) throws {
        xyStagesCalls += 1
        state.activeDPIStage = activeStage
        state.dpiStages = stagesX
        state.dpiStagesY = stagesY
    }

    func setDPI(_ dpi: Int) throws {
        singleDPICalls += 1
        state.dpiX = dpi
        state.dpiY = dpi
    }

    func setDPI(x: Int, y: Int) throws {
        xyDPICalls += 1
        state.dpiX = x
        state.dpiY = y
    }

    func setPollingRate(hz: Int) throws {
        state.pollingRateHz = hz
    }

    func setScrollMode(_ mode: ScrollWheelMode) throws {}
    func setScrollAcceleration(_ enabled: Bool) throws {}
    func setScrollSmartReel(_ enabled: Bool) throws {}
}
