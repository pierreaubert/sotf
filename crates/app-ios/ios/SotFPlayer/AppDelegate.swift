import UIKit
import AVFoundation
import AVKit
import MediaPlayer

@main
class AppDelegate: UIResponder, UIApplicationDelegate {

    var window: UIWindow?
    private var displayLink: CADisplayLink?
    private var gpuiStarted = false
    private let audioManager = AudioManager()

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
    ) -> Bool {
        // Set up audio session for background playback
        audioManager.configureAudioSession()
        configurePlatformObservers(application)

        // GPUI itself is started by SceneDelegate when the first scene
        // connects: apps built with the iOS 27 SDK must adopt the
        // UIScene life cycle, and the GPUI window can only become
        // visible once a UIWindowScene exists to attach it to.
        return true
    }

    // MARK: - Scene life cycle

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

    /// Launch the GPUI app — creates the GPUI window, Metal view, and
    /// opens the PlayerView. Returns immediately because on iOS the
    /// run loop is managed by UIApplicationMain. Called once, from
    /// `SceneDelegate.scene(_:willConnectTo:options:)`, which then
    /// hosts the GPUI view inside its scene window.
    func startGPUI() {
        guard !gpuiStarted else { return }
        gpuiStarted = true

        sotf_ios_start()

        // Set up a CADisplayLink so GPUI gets a render tick every frame.
        displayLink = CADisplayLink(target: self, selector: #selector(renderFrame))
        displayLink?.add(to: .main, forMode: .common)
    }

    @objc private func renderFrame() {
        gpui_ios_request_current_frame()
    }

    // MARK: - Lifecycle forwarding

    func applicationWillEnterForeground(_ application: UIApplication) {
        gpui_ios_will_enter_foreground(nil)
    }

    func applicationDidBecomeActive(_ application: UIApplication) {
        gpui_ios_did_become_active(nil)
    }

    func applicationWillResignActive(_ application: UIApplication) {
        gpui_ios_will_resign_active(nil)
    }

    func applicationDidEnterBackground(_ application: UIApplication) {
        gpui_ios_did_enter_background(nil)
    }

    func applicationWillTerminate(_ application: UIApplication) {
        NotificationCenter.default.removeObserver(self)
        gpui_ios_will_terminate(nil)
    }

    func applicationDidReceiveMemoryWarning(_ application: UIApplication) {
        NSLog("[AppDelegate] Memory warning received")
        sotf_ios_memory_warning()
    }

    private func configurePlatformObservers(_ application: UIApplication) {
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(handleDynamicTypeChanged),
            name: UIContentSizeCategory.didChangeNotification,
            object: nil
        )

        NotificationCenter.default.addObserver(
            self,
            selector: #selector(handleLowPowerModeChanged),
            name: .NSProcessInfoPowerStateDidChange,
            object: nil
        )

        sotf_ios_dynamic_type_scale_changed(
            IOSPlatformSupport.dynamicTypeScale(for: application.preferredContentSizeCategory)
        )
        sotf_ios_low_power_mode_changed(ProcessInfo.processInfo.isLowPowerModeEnabled)
    }

    @objc private func handleDynamicTypeChanged(notification: Notification) {
        let category = UIApplication.shared.preferredContentSizeCategory
        let scale = IOSPlatformSupport.dynamicTypeScale(for: category)
        NSLog("[AppDelegate] Dynamic Type changed: \(category.rawValue), scale=\(scale)")
        sotf_ios_dynamic_type_scale_changed(scale)
    }

    @objc private func handleLowPowerModeChanged(notification: Notification) {
        let enabled = ProcessInfo.processInfo.isLowPowerModeEnabled
        NSLog("[AppDelegate] Low Power Mode changed: \(enabled)")
        sotf_ios_low_power_mode_changed(enabled)
    }

}

// MARK: - Swift functions callable from Rust

/// Present the iOS document picker for importing music files.
/// Called from Rust when the user taps "Import Music".
@_cdecl("sotf_ios_show_document_picker")
func sotfIosShowDocumentPicker() {
    DispatchQueue.main.async {
        DocumentPicker.shared.presentPicker()
    }
}

final class RoutePickerViewController: UIViewController {
    let routePicker = AVRoutePickerView()

    override func viewDidLoad() {
        super.viewDidLoad()
        title = "Audio Output"
        view.backgroundColor = .systemBackground
        navigationItem.rightBarButtonItem = UIBarButtonItem(
            barButtonSystemItem: .done, target: self, action: #selector(dismissPicker)
        )

        let instructions = UILabel()
        instructions.text = "Tap the AirPlay button to choose an audio output. If no menu appears, check that an AirPlay or Bluetooth output is available and try again."
        instructions.font = .preferredFont(forTextStyle: .body)
        instructions.adjustsFontForContentSizeCategory = true
        instructions.numberOfLines = 0
        instructions.textAlignment = .center
        routePicker.accessibilityLabel = "Choose audio output"
        routePicker.translatesAutoresizingMaskIntoConstraints = false
        instructions.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(instructions)
        view.addSubview(routePicker)
        NSLayoutConstraint.activate([
            instructions.leadingAnchor.constraint(equalTo: view.layoutMarginsGuide.leadingAnchor),
            instructions.trailingAnchor.constraint(equalTo: view.layoutMarginsGuide.trailingAnchor),
            instructions.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 32),
            routePicker.topAnchor.constraint(equalTo: instructions.bottomAnchor, constant: 24),
            routePicker.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            routePicker.widthAnchor.constraint(equalToConstant: 64),
            routePicker.heightAnchor.constraint(equalToConstant: 64),
        ])
    }

    @objc private func dismissPicker() {
        dismiss(animated: true)
    }
}

/// Present the system AirPlay/Bluetooth control for direct user interaction.
@_cdecl("sotf_ios_show_route_picker")
func sotfIosShowRoutePicker() {
    DispatchQueue.main.async {
        guard let windowScene = UIApplication.shared.connectedScenes
            .compactMap({ $0 as? UIWindowScene })
            .first(where: { $0.activationState == .foregroundActive }),
              let rootVC = windowScene.windows.first(where: { $0.isKeyWindow })?.rootViewController else {
            NSLog("[AppDelegate] No active window to present AirPlay route picker")
            return
        }
        guard rootVC.presentedViewController == nil else { return }
        let picker = UINavigationController(rootViewController: RoutePickerViewController())
        picker.modalPresentationStyle = .formSheet
        rootVC.present(picker, animated: true)
    }
}

/// Return the path to the music directory inside the iOS sandbox.
/// The returned pointer is valid until the next call (static storage).
@_cdecl("sotf_ios_get_music_directory")
func sotfIosGetMusicDirectory() -> UnsafePointer<CChar>? {
    let path = DocumentPicker.musicDirectory.path
    // Store in a static to keep the C string alive
    struct Static {
        static var buffer: [CChar] = []
    }
    Static.buffer = Array(path.utf8CString)
    return Static.buffer.withUnsafeBufferPointer { $0.baseAddress }
}
