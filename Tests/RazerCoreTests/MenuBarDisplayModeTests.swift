import XCTest
@testable import RazerCore

final class MenuBarDisplayModeTests: XCTestCase {
    private func connectedStatus(percent: Int = 78) -> MenuStatusPresentation {
        MenuStatusModel.make(
            inputs: MenuStatusInputs(
                isConnected: true,
                batteryPercent: percent,
                isCharging: false,
                isLowBattery: false,
                connectionStatusLine: "Connected",
                remapperStatus: .disabled,
                showRemapperSection: false
            )
        )
    }

    private func disconnectedStatus() -> MenuStatusPresentation {
        MenuStatusModel.make(
            inputs: MenuStatusInputs(
                isConnected: false,
                batteryPercent: 0,
                isCharging: false,
                isLowBattery: false,
                connectionStatusLine: "Disconnected",
                remapperStatus: .disabled,
                showRemapperSection: false
            )
        )
    }

    func testAllDisplayModesWhileConnected() {
        let status = connectedStatus(percent: 84)
        XCTAssertEqual(
            MenuBarStatusFormatter.labelText(mode: .iconOnly, status: status, activeDPI: 1600, profileName: "FPS"),
            nil
        )
        XCTAssertEqual(
            MenuBarStatusFormatter.labelText(mode: .iconAndBattery, status: status, activeDPI: 1600, profileName: "FPS"),
            "84%"
        )
        XCTAssertEqual(
            MenuBarStatusFormatter.labelText(mode: .iconBatteryAndDPI, status: status, activeDPI: 1600, profileName: "FPS"),
            "84% • 1600"
        )
        XCTAssertEqual(
            MenuBarStatusFormatter.labelText(mode: .iconAndProfile, status: status, activeDPI: 1600, profileName: "FPS"),
            "FPS • 84%"
        )
    }

    func testDisconnectedHidesAllStatusTexts() {
        let status = disconnectedStatus()
        for mode in MenuBarDisplayMode.allCases {
            XCTAssertNil(
                MenuBarStatusFormatter.labelText(mode: mode, status: status, activeDPI: 1600, profileName: "Work")
            )
        }
    }

    func testTruncatesLongProfileNamesCleanly() {
        let status = connectedStatus(percent: 62)
        let text = MenuBarStatusFormatter.labelText(
            mode: .iconAndProfile,
            status: status,
            activeDPI: 800,
            profileName: "Very Long Competitive Gaming Profile"
        )
        XCTAssertEqual(text, "Very Long Comp… • 62%")
    }
}
