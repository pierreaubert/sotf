import AVKit
import AVFoundation
import MediaPlayer
@testable import SotFPlayer
import XCTest

final class PlatformSmokeTests: XCTestCase {
    func testImportKeepsDifferentRecordingsWithTheSameName() throws {
        let files = FileManager.default
        let root = files.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let music = root.appendingPathComponent("Music")
        try files.createDirectory(at: music, withIntermediateDirectories: true)
        defer { try? files.removeItem(at: root) }
        let source = root.appendingPathComponent("Track.wav")
        func importRecording(_ bytes: [UInt8]) throws -> URL {
            try Data(bytes).write(to: source)
            return try DocumentPicker.importItem(at: source, into: music)
        }
        let first = try importRecording([1, 2])
        let second = try importRecording([3, 4])
        XCTAssertNotEqual(first, second)
        XCTAssertEqual(try importRecording([3, 4]), second)
        XCTAssertEqual(try Data(contentsOf: first), Data([1, 2]))
        XCTAssertEqual(try Data(contentsOf: second), Data([3, 4]))
    }

    func testDynamicTypeScaleIsMonotonic() {
        let categories: [UIContentSizeCategory] = [
            .extraSmall,
            .small,
            .medium,
            .large,
            .extraLarge,
            .extraExtraLarge,
            .extraExtraExtraLarge,
            .accessibilityMedium,
            .accessibilityLarge,
            .accessibilityExtraLarge,
            .accessibilityExtraExtraLarge,
            .accessibilityExtraExtraExtraLarge,
        ]

        let scales = categories.map { IOSPlatformSupport.dynamicTypeScale(for: $0) }
        XCTAssertEqual(IOSPlatformSupport.dynamicTypeScale(for: .large), 1.0)
        XCTAssertTrue(zip(scales, scales.dropFirst()).allSatisfy { $0 <= $1 })
    }

    func testSafeAreaInsetsAreForwarded() {
        let insets = IOSPlatformSupport.safeAreaInsets(
            from: UIEdgeInsets(top: 44, left: 8, bottom: 34, right: 12)
        )

        XCTAssertEqual(insets, IOSPlatformInsets(top: 44, left: 8, bottom: 34, right: 12))
    }

    func testDisconnectPausesForWiredAndBluetoothAudio() {
        let personalOutputs: [AVAudioSession.Port] = [
            .headphones, .bluetoothA2DP, .bluetoothHFP, .bluetoothLE,
        ]
        for output in personalOutputs {
            XCTAssertTrue(AudioManager.shouldPauseForDisconnectedOutputs([output]))
        }
        XCTAssertFalse(AudioManager.shouldPauseForDisconnectedOutputs([]))
        XCTAssertFalse(AudioManager.shouldPauseForDisconnectedOutputs([.builtInSpeaker]))
    }

    func testRoutePickerIsVisibleAndDismissible() {
        let controller = RoutePickerViewController()
        controller.loadViewIfNeeded()

        XCTAssertTrue(controller.routePicker.isDescendant(of: controller.view))
        XCTAssertFalse(controller.routePicker.isHidden)
        XCTAssertEqual(controller.routePicker.accessibilityLabel, "Choose audio output")
        XCTAssertNotNil(controller.navigationItem.rightBarButtonItem)
    }
    func testInterruptionActivationResultsReachBridge() {
        enum ActivationError: Error { case unavailable }
        var events: [(Bool, Bool, Bool)] = []
        var activationCount = 0
        var failActivation = false
        let manager = AudioManager(
            activateSession: {
                activationCount += 1
                if failActivation { throw ActivationError.unavailable }
            },
            notifyInterruption: { events.append(($0, $1, $2)) }
        )
        func endInterruption(shouldResume: Bool) {
            manager.handleInterruption(notification: Notification(
                name: AVAudioSession.interruptionNotification,
                userInfo: [
                    AVAudioSessionInterruptionTypeKey: AVAudioSession.InterruptionType.ended.rawValue,
                    AVAudioSessionInterruptionOptionKey: shouldResume
                        ? AVAudioSession.InterruptionOptions.shouldResume.rawValue : 0,
                ]
            ))
        }

        endInterruption(shouldResume: false)
        XCTAssertEqual(activationCount, 0)
        XCTAssertEqual(events.count, 1)
        XCTAssertFalse(events[0].0)
        XCTAssertFalse(events[0].1)
        XCTAssertFalse(events[0].2)

        failActivation = true
        endInterruption(shouldResume: true)
        XCTAssertEqual(activationCount, 1)
        XCTAssertEqual(events.count, 2)
        XCTAssertFalse(events[1].0)
        XCTAssertFalse(events[1].1)
        XCTAssertTrue(events[1].2)

        failActivation = false
        endInterruption(shouldResume: true)
        XCTAssertEqual(activationCount, 2)
        XCTAssertEqual(events.count, 3)
        XCTAssertFalse(events[2].0)
        XCTAssertTrue(events[2].1)
        XCTAssertFalse(events[2].2)
    }

    func testInjectedInterruptionObserverWithPlayback() throws {
        let center = NotificationCenter.default
        let session = AVAudioSession.sharedInstance()
        func post(_ target: NotificationCenter, _ type: AVAudioSession.InterruptionType, resume: Bool = false) {
            target.post(name: AVAudioSession.interruptionNotification, object: session, userInfo: [
                AVAudioSessionInterruptionTypeKey: type.rawValue,
                AVAudioSessionInterruptionOptionKey: resume ? AVAudioSession.InterruptionOptions.shouldResume.rawValue : 0,
            ])
        }
        func playback() -> (Double, Double)? {
            guard let info = MPNowPlayingInfoCenter.default().nowPlayingInfo,
                  let rate = info[MPNowPlayingInfoPropertyPlaybackRate] as? Double,
                  let time = info[MPNowPlayingInfoPropertyElapsedPlaybackTime] as? Double else { return nil }
            return (rate, time)
        }
        func waitFor(_ label: String, timeout: TimeInterval = 10, _ predicate: () -> Bool) {
            let end = Date().addingTimeInterval(timeout)
            while Date() < end && !predicate() { RunLoop.current.run(until: Date().addingTimeInterval(0.05)) }
            XCTAssertTrue(predicate(), "\(label), actual=\(String(describing: playback()))")
        }
        func activateAccessibleElement(_ label: String) -> Bool {
            var seen = Set<ObjectIdentifier>()
            func visit(_ element: NSObject, _ depth: Int) -> Bool {
                guard depth < 40, seen.insert(ObjectIdentifier(element)).inserted else { return false }
                if element.accessibilityLabel == label && element.accessibilityActivate() { return true }
                if let view = element as? UIView {
                    for child in view.subviews where visit(child, depth + 1) { return true }
                }
                let count = element.accessibilityElementCount()
                if count > 0 && count < 1000 {
                    for index in 0..<count {
                        if let child = element.accessibilityElement(at: index) as? NSObject, visit(child, depth + 1) { return true }
                    }
                }
                return false
            }
            return UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
                .flatMap(\.windows).contains { visit($0, 0) }
        }
        for label in ["Library", "Music — Unknown Artist", "Play now"] {
            var activated = false
            waitFor("accessibility action \(label)", timeout: 20) {
                if !activated { activated = activateAccessibleElement(label) }
                return activated
            }
            guard activated else { return }
        }
        waitFor("real track playing before injected notification", timeout: 30) { playback()?.0 == 1 }
        guard playback()?.0 == 1 else { return }
        post(center, .began)
        waitFor("playing interruption pauses") { playback()?.0 == 0 }
        let interruptedPosition = playback()?.1 ?? -1
        post(center, .ended, resume: true)
        waitFor("resumable interruption resumes") { playback()?.0 == 1 }
        waitFor("resumed audio advances") { (playback()?.1 ?? -1) > interruptedPosition + 0.3 }
        sotf_ios_remote_pause()
        waitFor("user pause takes effect") { playback()?.0 == 0 }
        post(center, .began)
        post(center, .ended, resume: true)
        RunLoop.current.run(until: Date().addingTimeInterval(0.6))
        XCTAssertEqual(playback()?.0, 0, "user-paused track must stay paused")
        sotf_ios_remote_play()
        waitFor("user resumes") { playback()?.0 == 1 }
        post(center, .began)
        waitFor("second interruption pauses") { playback()?.0 == 0 }
        post(center, .ended, resume: false)
        RunLoop.current.run(until: Date().addingTimeInterval(0.6))
        XCTAssertEqual(playback()?.0, 0, "non-resumable interruption must remain paused")
        sotf_ios_remote_play()
        waitFor("user resumes after non-resumable") { playback()?.0 == 1 }
        enum ActivationFailure: Error { case simulated }
        let isolatedCenter = NotificationCenter()
        let manager = AudioManager(activateSession: { throw ActivationFailure.simulated }, notificationCenter: isolatedCenter)
        manager.configureAudioSession()
        post(isolatedCenter, .began)
        waitFor("failed-activation interruption pauses") { playback()?.0 == 0 }
        post(isolatedCenter, .ended, resume: true)
        RunLoop.current.run(until: Date().addingTimeInterval(0.6))
        XCTAssertEqual(playback()?.0, 0, "failed activation must remain paused")
        withExtendedLifetime(manager) {}
    }

}
