import UIKit
import AVFoundation

@main
class AppDelegate: UIResponder, UIApplicationDelegate {

    var window: UIWindow?
    private var displayLink: CADisplayLink?
    private var gpuiStarted = false
    private let audioManager = TVAudioManager()

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
    ) -> Bool {
        // Set up audio session for background playback
        audioManager.configureAudioSession()

        return true
    }

    func application(
        _ application: UIApplication,
        configurationForConnecting connectingSceneSession: UISceneSession,
        options: UIScene.ConnectionOptions
    ) -> UISceneConfiguration {
        let configuration = UISceneConfiguration(
            name: "Default Configuration",
            sessionRole: connectingSceneSession.role
        )
        configuration.delegateClass = SceneDelegate.self
        return configuration
    }

    func startGPUI() {
        guard !gpuiStarted else { return }
        gpuiStarted = true
        sotf_tvos_start()
        displayLink = CADisplayLink(target: self, selector: #selector(renderFrame))
        displayLink?.add(to: .main, forMode: .common)
    }

    @objc private func renderFrame() {
        gpui_ios_request_current_frame()
    }

    func applicationWillTerminate(_ application: UIApplication) {
        gpui_ios_will_terminate(nil)
    }
}

class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var gpuiWindowHandle: UnsafeMutableRawPointer?

    func scene(
        _ scene: UIScene,
        willConnectTo session: UISceneSession,
        options connectionOptions: UIScene.ConnectionOptions
    ) {
        guard let windowScene = scene as? UIWindowScene,
              let appDelegate = UIApplication.shared.delegate as? AppDelegate else {
            NSLog("[tvOS] Unable to connect GPUI scene")
            return
        }
        appDelegate.startGPUI()
        let hostWindow = UIWindow(windowScene: windowScene)
        let hostController = UIViewController()
        hostWindow.rootViewController = hostController
        window = hostWindow
        hostWindow.makeKeyAndVisible()
        gpuiWindowHandle = gpui_ios_attach_to_view(
            Unmanaged.passUnretained(hostController.view).toOpaque()
        )
        if gpuiWindowHandle == nil {
            NSLog("[tvOS] No GPUI window available to attach")
        }
        gpui_ios_request_current_frame()
    }

    func sceneDidDisconnect(_ scene: UIScene) {
        if let gpuiWindowHandle {
            gpui_ios_detach_view(gpuiWindowHandle)
            self.gpuiWindowHandle = nil
        }
        window = nil
    }

    func sceneWillEnterForeground(_ scene: UIScene) {
        gpui_ios_will_enter_foreground(nil)
    }

    func sceneDidBecomeActive(_ scene: UIScene) {
        gpui_ios_did_become_active(nil)
        gpui_ios_request_current_frame()
    }

    func sceneWillResignActive(_ scene: UIScene) {
        gpui_ios_will_resign_active(nil)
    }

    func sceneDidEnterBackground(_ scene: UIScene) {
        gpui_ios_did_enter_background(nil)
    }
}

// MARK: - Swift functions callable from Rust

/// Return the path to the music directory inside the tvOS sandbox.
@_cdecl("sotf_tvos_get_music_directory")
func sotfTvosGetMusicDirectory() -> UnsafePointer<CChar>? {
    let documentsDir = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first!
    let musicDir = documentsDir.appendingPathComponent("Music")

    // Create the directory if it doesn't exist
    try? FileManager.default.createDirectory(at: musicDir, withIntermediateDirectories: true)

    let path = musicDir.path
    struct Static {
        static var buffer: [CChar] = []
    }
    Static.buffer = Array(path.utf8CString)
    return Static.buffer.withUnsafeBufferPointer { $0.baseAddress }
}
