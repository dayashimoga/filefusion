import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'src/mobile_app.dart';
import 'src/mobile_rust_ffi_bridge.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();

  final bridge = MobileRustFfiBridge();
  final coreController = FileFusionCoreController(bridge: bridge);
  final themeController = ThemeController();

  // Initialize core bridge asynchronously
  coreController.initializeCore();

  runApp(FileFusionMobileApp(coreController: coreController, themeController: themeController));
}
