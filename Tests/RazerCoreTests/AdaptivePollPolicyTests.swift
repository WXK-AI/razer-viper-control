import XCTest
@testable import RazerCore

final class AdaptivePollPolicyTests: XCTestCase {
    func testConnectedHiddenWithActiveRemovalMonitoringUsesIdle30sInterval() {
        let interval = AdaptivePollPolicy.interval(
            isConnected: true,
            isUIVisible: false,
            removalMonitoringStatus: .active,
            hasPendingAutoApply: false
        )
        XCTAssertEqual(interval, AdaptivePollPolicy.idleIntervalSeconds)
        XCTAssertEqual(interval, 30)
    }

    func testVisibleUIUsesActive5sIntervalEvenWhenConnected() {
        let interval = AdaptivePollPolicy.interval(
            isConnected: true,
            isUIVisible: true,
            removalMonitoringStatus: .active,
            hasPendingAutoApply: false
        )
        XCTAssertEqual(interval, AdaptivePollPolicy.activeIntervalSeconds)
        XCTAssertEqual(interval, 5)
    }

    func testDisconnectedUsesActive5sInterval() {
        let interval = AdaptivePollPolicy.interval(
            isConnected: false,
            isUIVisible: false,
            removalMonitoringStatus: .active,
            hasPendingAutoApply: false
        )
        XCTAssertEqual(interval, AdaptivePollPolicy.activeIntervalSeconds)
    }

    func testDegradedOrUnavailableRemovalMonitoringUsesActive5sInterval() {
        XCTAssertEqual(
            AdaptivePollPolicy.interval(
                isConnected: true,
                isUIVisible: false,
                removalMonitoringStatus: .degradedNoStableIdentity,
                hasPendingAutoApply: false
            ),
            AdaptivePollPolicy.activeIntervalSeconds
        )
        XCTAssertEqual(
            AdaptivePollPolicy.interval(
                isConnected: true,
                isUIVisible: false,
                removalMonitoringStatus: .unavailable("error"),
                hasPendingAutoApply: false
            ),
            AdaptivePollPolicy.activeIntervalSeconds
        )
    }

    func testPendingAutoApplyUsesActive5sInterval() {
        let interval = AdaptivePollPolicy.interval(
            isConnected: true,
            isUIVisible: false,
            removalMonitoringStatus: .active,
            hasPendingAutoApply: true
        )
        XCTAssertEqual(interval, AdaptivePollPolicy.activeIntervalSeconds)
    }

    func testCadenceDescriptions() {
        XCTAssertEqual(AdaptivePollPolicy.cadenceDescription(interval: 5), "5s (active)")
        XCTAssertEqual(AdaptivePollPolicy.cadenceDescription(interval: 30), "30s (power-saving idle)")
    }
}
