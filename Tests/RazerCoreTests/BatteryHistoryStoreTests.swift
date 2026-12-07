import XCTest
@testable import RazerCore

final class BatteryHistoryStoreTests: XCTestCase {
    func testDeduplicatesUnchangedSamplesWithinMinimumInterval() {
        var store = BatteryHistoryStore(maxSamples: 10, minimumUnchangedInterval: 60)
        let t0 = Date(timeIntervalSince1970: 1_000)

        store.record(percent: 82, isCharging: false, at: t0)
        store.record(percent: 82, isCharging: false, at: t0.addingTimeInterval(30))
        XCTAssertEqual(store.samples.count, 1)

        store.record(percent: 82, isCharging: false, at: t0.addingTimeInterval(60))
        XCTAssertEqual(store.samples.count, 2)
    }

    func testRecordsImmediateChangeInPercentOrChargingState() {
        var store = BatteryHistoryStore(maxSamples: 10, minimumUnchangedInterval: 60)
        let t0 = Date(timeIntervalSince1970: 1_000)

        store.record(percent: 82, isCharging: false, at: t0)
        store.record(percent: 81, isCharging: false, at: t0.addingTimeInterval(5))
        store.record(percent: 81, isCharging: true, at: t0.addingTimeInterval(10))
        XCTAssertEqual(store.samples.count, 3)
    }

    func testEvictsOldestSamplesBeyondCapacity() {
        var store = BatteryHistoryStore(maxSamples: 3, minimumUnchangedInterval: 0)
        let t0 = Date(timeIntervalSince1970: 1_000)

        for i in 1...5 {
            store.record(percent: 100 - i, isCharging: false, at: t0.addingTimeInterval(Double(i * 60)))
        }
        XCTAssertEqual(store.samples.count, 3)
        XCTAssertEqual(store.samples.map(\.percent), [97, 96, 95])
    }

    func testEstimatedDrainPerHourRequiresNonChargingSpanAndDrop() {
        var store = BatteryHistoryStore(maxSamples: 10, minimumUnchangedInterval: 0)
        let t0 = Date(timeIntervalSince1970: 1_000)

        store.record(percent: 90, isCharging: false, at: t0)
        XCTAssertNil(store.estimatedDrainPerHour)

        // Too short (< 5 min)
        store.record(percent: 89, isCharging: false, at: t0.addingTimeInterval(120))
        XCTAssertNil(store.estimatedDrainPerHour)

        // 30 minutes elapsed, dropped from 90% to 88% -> 4%/hr
        store.record(percent: 88, isCharging: false, at: t0.addingTimeInterval(1_800))
        let drain = store.estimatedDrainPerHour
        XCTAssertNotNil(drain)
        XCTAssertEqual(drain ?? 0, 4.0, accuracy: 0.001)

        // Charging sample interrupts trailing run
        store.record(percent: 89, isCharging: true, at: t0.addingTimeInterval(2_400))
        XCTAssertNil(store.estimatedDrainPerHour)
    }
}
