import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'src/mobile_app.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();

  final bridge = InMemoryFileFusionBridge();
  final coreController = FileFusionCoreController(bridge: bridge);
  final themeController = ThemeController();

  // Initialize core bridge asynchronously
  coreController.initializeCore();

  runApp(
    FileFusionMobileApp(
      coreController: coreController,
      themeController: themeController,
    ),
  );
}
