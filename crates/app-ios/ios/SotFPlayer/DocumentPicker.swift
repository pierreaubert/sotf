import UIKit
import UniformTypeIdentifiers

/// Presents a document picker for importing audio files into the app sandbox.
///
/// Selected files are copied into Documents/Music/ and the Rust side is
/// notified via FFI so the library scanner can pick them up.
class DocumentPicker: NSObject, UIDocumentPickerDelegate {

    static let shared = DocumentPicker()

    /// Music directory inside the app sandbox
    static var musicDirectory: URL {
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first!
        let musicDir = docs.appendingPathComponent("Music", isDirectory: true)
        try? FileManager.default.createDirectory(at: musicDir, withIntermediateDirectories: true)
        return musicDir
    }

    /// Present the document picker from the key window's root view controller
    func presentPicker() {
        // Note: `.folder` cannot be combined with `asCopy: true` in UIKit
        // (doing so raises an NSInvalidArgumentException at runtime).
        let supportedTypes: [UTType] = [
            .audio,
            .mp3,
            .mpeg4Audio,
            UTType("public.flac") ?? .audio,
            UTType("org.xiph.ogg-vorbis") ?? .audio,
            UTType("com.microsoft.waveform-audio") ?? .audio,
            UTType("org.aomedia.iamf") ?? .audio
        ]

        let picker = UIDocumentPickerViewController(forOpeningContentTypes: supportedTypes, asCopy: true)
        picker.delegate = self
        picker.allowsMultipleSelection = true

        guard let windowScene = UIApplication.shared.connectedScenes
            .compactMap({ $0 as? UIWindowScene })
            .first(where: { $0.activationState == .foregroundActive }),
              let rootVC = windowScene.windows.first(where: { $0.isKeyWindow })?.rootViewController,
              rootVC.presentedViewController == nil else {
            NSLog("[DocumentPicker] No root view controller to present from")
            return
        }

        rootVC.present(picker, animated: true)
    }

    // MARK: - UIDocumentPickerDelegate

    /// Move a picker-owned copy into the library, reusing identical imports.
    static func importItem(at source: URL, into directory: URL) throws -> URL {
        let files = FileManager.default
        let name = source.lastPathComponent
        let stem = source.deletingPathExtension().lastPathComponent
        let suffix = source.pathExtension.isEmpty ? "" : "." + source.pathExtension
        var destination = directory.appendingPathComponent(name)
        var copyNumber = 2
        while files.fileExists(atPath: destination.path) {
            if files.contentsEqual(atPath: source.path, andPath: destination.path) {
                return destination
            }
            destination = directory.appendingPathComponent("\(stem) (\(copyNumber))\(suffix)")
            copyNumber += 1
        }
        try files.moveItem(at: source, to: destination)
        return destination
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        let musicDir = DocumentPicker.musicDirectory
        DispatchQueue.global(qos: .userInitiated).async {
            var importedPaths: [String] = []

            for url in urls {
                do {
                    let destination = try DocumentPicker.importItem(at: url, into: musicDir)
                    importedPaths.append(destination.path)
                    NSLog("[DocumentPicker] Imported: \(destination.lastPathComponent)")
                } catch {
                    NSLog("[DocumentPicker] Failed to import \(url.lastPathComponent): \(error)")
                }
            }

            if !importedPaths.isEmpty {
                // Notify Rust that files were imported
                let json = try? JSONSerialization.data(
                    withJSONObject: importedPaths,
                    options: []
                )
                if let json = json, let jsonStr = String(data: json, encoding: .utf8) {
                    jsonStr.withCString { cStr in
                        sotf_ios_files_imported(cStr)
                    }
                }
            }
        }
    }

    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
        NSLog("[DocumentPicker] Cancelled")
    }
}
