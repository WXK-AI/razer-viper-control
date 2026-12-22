import CoreGraphics
import XCTest
@testable import RazerCore

final class InputRemapperMousePostingTests: XCTestCase {
    private struct PostedMouse: Equatable {
        let type: CGEventType
        let location: CGPoint
        let marker: Int64
    }

    private func installMouseProbe(_ remapper: InputRemapper) -> () -> [PostedMouse] {
        let lock = NSLock()
        var posted: [PostedMouse] = []
        remapper.postMouseEvent = { event in
            lock.lock()
            posted.append(PostedMouse(
                type: event.type,
                location: event.location,
                marker: event.getIntegerValueField(.eventSourceUserData)
            ))
            lock.unlock()
        }
        return {
            lock.lock()
            defer { lock.unlock() }
            return posted
        }
    }

    func testWheelMappedClickLandsWhereTheScrollHappened() throws {
        guard let event = CGEvent(
            scrollWheelEvent2Source: nil,
            units: .line,
            wheelCount: 1,
            wheel1: 1,
            wheel2: 0,
            wheel3: 0
        ) else {
            throw XCTSkip("CGEvent scroll creation unavailable in this environment")
        }
        event.location = CGPoint(x: 123, y: 45)

        let remapper = InputRemapper()
        let snapshot = installMouseProbe(remapper)
        var mappings = PhysicalControl.defaultButtonMappings()
        mappings[.wheelUp] = .mouseButton(.left)
        remapper.updateProfile(MouseProfile(
            name: "Wheel click",
            dpiStages: [800],
            activeStage: 1,
            pollingRateHz: 1000,
            buttonMappings: mappings,
            remapperEnabled: true
        ))

        XCTAssertNil(remapper.processScrollWheelEvent(event), "The mapped tick must be consumed")

        let posted = snapshot()
        XCTAssertEqual(posted.map(\.type), [.leftMouseDown, .leftMouseUp])
        for mouse in posted {
            XCTAssertEqual(mouse.location.x, 123, accuracy: 1)
            XCTAssertEqual(mouse.location.y, 45, accuracy: 1)
            XCTAssertEqual(mouse.marker, InputRemapperEngine.syntheticMarker)
        }
    }

    func testRecoveryReleaseLandsAtTheCursorInGlobalDisplayCoordinates() throws {
        guard let cursor = CGEvent(source: nil)?.location else {
            throw XCTSkip("Cursor position unavailable in this environment")
        }
        let remapper = InputRemapper()
        let snapshot = installMouseProbe(remapper)
        remapper.seedRemappedHold(control: .sideButton1, target: .left)

        remapper.pause()

        let posted = snapshot()
        XCTAssertEqual(posted.map(\.type), [.leftMouseUp])
        let release = try XCTUnwrap(posted.first)
        XCTAssertEqual(release.location.x, cursor.x, accuracy: 1)
        XCTAssertEqual(release.location.y, cursor.y, accuracy: 1)
    }
}
