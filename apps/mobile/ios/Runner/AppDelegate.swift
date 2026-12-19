import Flutter
import UIKit
import UniformTypeIdentifiers

/// iOS host implementing UIDocumentPickerViewController security-scoped streaming
/// into app sandbox cache and UIActivityViewController Share Sheet (`PLAT-IOS`, `16.2.1`).
@main
@objc class AppDelegate: FlutterAppDelegate, UIDocumentPickerDelegate {
  private let channelName = "com.filefusion.mobile/storage"
  private var pendingPickResult: FlutterResult?

  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    GeneratedPluginRegistrant.register(with: self)

    if let controller = window?.rootViewController as? FlutterViewController {
      let channel = FlutterMethodChannel(name: channelName, binaryMessenger: controller.binaryMessenger)
      channel.setMethodCallHandler { [weak self] call, result in
        self?.handleMethodCall(call, result: result, presenter: controller)
      }
    }

    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  private func handleMethodCall(_ call: FlutterMethodCall, result: @escaping FlutterResult, presenter: UIViewController) {
    let args = call.arguments as? [String: Any] ?? [:]
    switch call.method {
    case "pickDocuments":
      guard pendingPickResult == nil else {
        result(FlutterError(code: "FF-ERR-BUSY", message: "Document picker already presented", details: nil))
        return
      }
      let allowMultiple = args["allowMultiple"] as? Bool ?? true
      let picker = UIDocumentPickerViewController(forOpeningContentTypes: [UTType.item], asCopy: true)
      picker.allowsMultipleSelection = allowMultiple
      picker.delegate = self
      pendingPickResult = result
      presenter.present(picker, animated: true)

    case "stageScopedUri":
      guard let rawUri = args["uri"] as? String, let url = URL(string: rawUri) else {
        result(FlutterError(code: "FF-ERR-ARG", message: "Missing or invalid uri", details: nil))
        return
      }
      let preferredName = args["displayName"] as? String
      do {
        let staged = try stageUrlToCache(url: url, preferredName: preferredName)
        result(staged)
      } catch {
        result(FlutterError(code: "FF-ERR-IO", message: error.localizedDescription, details: nil))
      }

    case "exportToShareSheet":
      guard let filePath = args["filePath"] as? String else {
        result(FlutterError(code: "FF-ERR-ARG", message: "Missing filePath", details: nil))
        return
      }
      let url = URL(fileURLWithPath: filePath)
      let activity = UIActivityViewController(activityItems: [url], applicationActivities: nil)
      presenter.present(activity, animated: true)
      result(true)

    default:
      result(FlutterMethodNotImplemented)
    }
  }

  func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
    guard let callback = pendingPickResult else { return }
    pendingPickResult = nil
    var stagedPaths: [String] = []
    do {
      for url in urls {
        stagedPaths.append(try stageUrlToCache(url: url, preferredName: nil))
      }
      callback(stagedPaths)
    } catch {
      callback(FlutterError(code: "FF-ERR-IO", message: error.localizedDescription, details: nil))
    }
  }

  func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
    pendingPickResult?([])
    pendingPickResult = nil
  }

  private func stageUrlToCache(url: URL, preferredName: String?) throws -> String {
    let accessed = url.startAccessingSecurityScopedResource()
    defer {
      if accessed { url.stopAccessingSecurityScopedResource() }
    }
    let fm = FileManager.default
    let cacheDir = fm.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("ff_staged", isDirectory: true)
    try fm.createDirectory(at: cacheDir, withIntermediateDirectories: true)

    let rawName = preferredName ?? url.lastPathComponent
    let safeName = rawName.replacingOccurrences(of: "..", with: "_")
    let target = cacheDir.appendingPathComponent(safeName.isEmpty ? "staged_\(Int(Date().timeIntervalSince1970))" : safeName)
    if fm.fileExists(atPath: target.path) {
      try fm.removeItem(at: target)
    }
    try fm.copyItem(at: url, to: target)
    return target.path
  }
}
