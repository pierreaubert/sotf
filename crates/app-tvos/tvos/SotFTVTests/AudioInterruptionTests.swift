import AVFoundation
@testable import SotFTV
import XCTest

final class AudioInterruptionTests: XCTestCase {
    func testInterruptionReportsActivationOutcome() {
        enum ActivationError: Error { case unavailable }
        var events: [(Bool, Bool, Bool)] = []
        var attempts = 0
        var fail = false
        let manager = TVAudioManager(
            activateSession: {
                attempts += 1
                if fail { throw ActivationError.unavailable }
            },
            notifyInterruption: { events.append(($0, $1, $2)) }
        )
        func notify(_ type: AVAudioSession.InterruptionType, shouldResume: Bool = false) {
            manager.handleInterruption(notification: Notification(
                name: AVAudioSession.interruptionNotification,
                userInfo: [
                    AVAudioSessionInterruptionTypeKey: type.rawValue,
                    AVAudioSessionInterruptionOptionKey: shouldResume
                        ? AVAudioSession.InterruptionOptions.shouldResume.rawValue : 0,
                ]
            ))
        }

        notify(.began)
        XCTAssertEqual(events.count, 1)
        XCTAssertTrue(events[0].0)
        XCTAssertFalse(events[0].1)
        XCTAssertFalse(events[0].2)

        notify(.ended)
        XCTAssertEqual(attempts, 0)
        XCTAssertEqual(events.count, 2)
        XCTAssertFalse(events[1].0)
        XCTAssertFalse(events[1].1)
        XCTAssertFalse(events[1].2)

        fail = true
        notify(.ended, shouldResume: true)
        XCTAssertEqual(attempts, 1)
        XCTAssertEqual(events.count, 3)
        XCTAssertFalse(events[2].0)
        XCTAssertFalse(events[2].1)
        XCTAssertTrue(events[2].2)

        fail = false
        notify(.ended, shouldResume: true)
        XCTAssertEqual(attempts, 2)
        XCTAssertEqual(events.count, 4)
        XCTAssertFalse(events[3].0)
        XCTAssertTrue(events[3].1)
        XCTAssertFalse(events[3].2)
    }
}
