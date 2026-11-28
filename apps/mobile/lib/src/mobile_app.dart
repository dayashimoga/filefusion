import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'mobile_shell_host.dart';
import 'scoped_storage_bridge.dart';

/// Root mobile application widget for Android and iOS (`PLAT-AND`, `PLAT-IOS`).
class FileFusionMobileApp extends StatelessWidget {
  const FileFusionMobileApp({
    super.key,
    required this.coreController,
    required this.themeController,
    this.storageBridge,
  });

  final FileFusionCoreController coreController;
  final ThemeController themeController;
  final ScopedStorageBridge? storageBridge;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: themeController,
      builder: (context, _) {
        return MaterialApp(
          title: 'FileFusion',
          debugShowCheckedModeBanner: false,
          theme: FileFusionTheme.light(),
          darkTheme: FileFusionTheme.dark(),
          themeMode: themeController.themeMode,
          home: FileFusionMobileHome(
            coreController: coreController,
            themeController: themeController,
            storageBridge: storageBridge,
          ),
        );
      },
    );
  }
}
