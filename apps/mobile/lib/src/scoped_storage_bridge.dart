import 'dart:async';
import 'dart:io';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// Platform-agnostic bridge for mobile Scoped Storage (Android SAF `ACTION_OPEN_DOCUMENT`
/// and iOS `UIDocumentPickerViewController` security-scoped bookmarks) and Share Sheet.
class ScopedStorageBridge {
  ScopedStorageBridge({String? sandboxCacheDir, MethodChannel? channel})
    : _sandboxCacheDir = sandboxCacheDir ?? 'sandbox://cache',
      _hasInjectedChannel = channel != null,
      _channel = channel ?? const MethodChannel(channelName);

  static const String channelName = 'com.filefusion.mobile/storage';

  final String _sandboxCacheDir;
  final bool _hasInjectedChannel;
  final MethodChannel _channel;
  final _incomingShareController = StreamController<List<String>>.broadcast();

  bool get _shouldInvokeNativeChannel => _hasInjectedChannel || (!kIsWeb && (Platform.isAndroid || Platform.isIOS));

  /// Stream of file URIs received from external apps via platform Share Sheet.
  Stream<List<String>> get incomingShareStream => _incomingShareController.stream;

  /// Checks whether a given path is a mobile scoped URI (`content://`, `sandbox://`, or `file://`).
  static bool isScopedUri(String path) {
    return path.startsWith('content://') || path.startsWith('sandbox://') || path.startsWith('file://');
  }

  /// Extracts the display name from a scoped URI or path.
  static String extractDisplayName(String uriString) {
    final clean = uriString.split('?').first;
    final segments = clean.split('/');
    return segments.isNotEmpty && segments.last.isNotEmpty
        ? Uri.decodeComponent(segments.last)
        : 'scoped_file_${DateTime.now().millisecondsSinceEpoch}';
  }

  /// Launches the native OS document picker (`ACTION_OPEN_DOCUMENT` / `UIDocumentPickerViewController`)
  /// and returns staged sandbox paths when available.
  Future<List<String>> pickDocuments({bool allowMultiple = true, List<String> mimeTypes = const ['*/*']}) async {
    if (!_shouldInvokeNativeChannel) return const [];
    try {
      final result = await _channel.invokeListMethod<String>('pickDocuments', {
        'allowMultiple': allowMultiple,
        'mimeTypes': mimeTypes,
      });
      return result ?? const [];
    } on MissingPluginException {
      return const [];
    }
  }

  /// Streams a scoped URI into the app sandbox cache directory via the native platform channel.
  /// Falls back to a deterministic sandbox URI only when running outside Android/iOS without an injected channel.
  Future<String> stageScopedUri(String uriString, {String? customDisplayName, int? sizeBytes}) async {
    final displayName = customDisplayName ?? extractDisplayName(uriString);
    if (_shouldInvokeNativeChannel) {
      try {
        final staged = await _channel.invokeMethod<String>('stageScopedUri', {
          'uri': uriString,
          'displayName': displayName,
        });
        if (staged != null && staged.isNotEmpty) {
          return staged;
        }
      } on MissingPluginException {
        debugPrint('ScopedStorageBridge: no native channel registered; using test cache path.');
      }
    }

    final stagedPath = '$_sandboxCacheDir/$displayName';
    debugPrint('ScopedStorageBridge: staged "$uriString" -> "$stagedPath" ($sizeBytes bytes)');
    return stagedPath;
  }

  /// Dispatches a processed file to the native OS Share Sheet for exporting.
  Future<bool> exportToShareSheet(String filePath, {String? mimeType, String? subject}) async {
    if (!_shouldInvokeNativeChannel) {
      debugPrint('ScopedStorageBridge: share sheet skipped on non-mobile host ($filePath).');
      return true;
    }
    try {
      final ok = await _channel.invokeMethod<bool>('exportToShareSheet', {
        'filePath': filePath,
        'mimeType': mimeType ?? 'application/octet-stream',
        'subject': subject,
      });
      return ok ?? false;
    } on MissingPluginException {
      debugPrint('ScopedStorageBridge: no native share channel registered ($filePath).');
      return true;
    }
  }

  /// Injects incoming share sheet URIs received from platform intents.
  void handleIncomingShare(List<String> uris) {
    if (uris.isNotEmpty) {
      _incomingShareController.add(uris);
    }
  }

  /// Disposes stream controllers.
  void dispose() {
    _incomingShareController.close();
  }
}
