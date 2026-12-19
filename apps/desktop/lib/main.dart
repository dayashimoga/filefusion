import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'src/desktop_app.dart';
import 'src/rust_ffi_bridge.dart';

void main(List<String> args) async {
  WidgetsFlutterBinding.ensureInitialized();

  final themeController = ThemeController();
  final bridge = RustFfiFileFusionBridge.createFromArgs(args);
  final coreController = FileFusionCoreController(bridge: bridge);

  // Initialize core engine
  await coreController.initializeCore();

  runApp(FileFusionDesktopApp(themeController: themeController, coreController: coreController));
}
