import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'src/desktop_app.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  final themeController = ThemeController();
  final bridge = InMemoryFileFusionBridge();
  final coreController = FileFusionCoreController(bridge: bridge);

  // Initialize core engine
  await coreController.initializeCore();

  runApp(
    FileFusionDesktopApp(
      themeController: themeController,
      coreController: coreController,
    ),
  );
}
