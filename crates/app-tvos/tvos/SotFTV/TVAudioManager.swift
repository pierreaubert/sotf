import AVFoundation
import UIKit

/// Manages the AVAudioSession for tvOS background audio playback.
///
/// tvOS differences from iOS:
/// - No MPRemoteCommandCenter (Siri Remote buttons handled via UIResponder)
/// - No MPNowPlayingInfoCenter (no lock screen / Control Center metadata)
/// - Audio session uses .duckOthers to play alongside system sounds
class TVAudioManager: NSObject {
    private let activateSession: () throws -> Void
    private let notifyInterruption: (Bool, Bool, Bool) -> Void

    init(
        activateSession: @escaping () throws -> Void = { try AVAudioSession.sharedInstance().setActive(true) },
        notifyInterruption: @escaping (Bool, Bool, Bool) -> Void = sotf_tvos_audio_interrupted
    ) {
        self.activateSession = activateSession
        self.notifyInterruption = notifyInterruption
        super.init()
    }

    /// Configure the AVAudioSession for media playback.
    func configureAudioSession() {
        let session = AVAudioSession.sharedInstance()
        do {
            try session.setCategory(.playback, mode: .default, options: [.duckOthers])
            try session.setActive(true)
            print("[tvOS Audio] Session configured for playback")
        } catch {
            print("[tvOS Audio] Failed to configure session: \(error)")
        }

        // Listen for audio interruptions (e.g. Siri activation)
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(handleInterruption),
            name: AVAudioSession.interruptionNotification,
            object: session
        )
    }

    @objc func handleInterruption(notification: Notification) {
        guard let info = notification.userInfo,
              let typeValue = info[AVAudioSessionInterruptionTypeKey] as? UInt,
              let type = AVAudioSession.InterruptionType(rawValue: typeValue) else {
            return
        }

        switch type {
        case .began:
            notifyInterruption(true, false, false)
        case .ended:
            var mayResume = false
            var activationFailed = false
            if let optionsValue = info[AVAudioSessionInterruptionOptionKey] as? UInt {
                let options = AVAudioSession.InterruptionOptions(rawValue: optionsValue)
                if options.contains(.shouldResume) {
                    do {
                        try activateSession()
                        mayResume = true
                    } catch {
                        activationFailed = true
                        print("[tvOS Audio] Failed to reactivate session: \(error)")
                    }
                }
            }
            notifyInterruption(false, mayResume, activationFailed)
        @unknown default:
            break
        }
    }
}
