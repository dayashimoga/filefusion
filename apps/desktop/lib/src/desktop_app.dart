import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'desktop_shell_host.dart';

/// Top-level Desktop Application root widget (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`).
class FileFusionDesktopApp extends StatelessWidget {
  const FileFusionDesktopApp({
    super.key,
    required this.themeController,
    required this.coreController,
  });

  final ThemeController themeController;
  final FileFusionCoreController coreController;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: themeController,
      builder: (context, _) {
        return MaterialApp(
          title: 'FileFusion Desktop',
          debugShowCheckedModeBanner: false,
          theme: FileFusionTheme.light(),
          darkTheme: FileFusionTheme.dark(),
          themeMode: themeController.themeMode,
          home: FileFusionDesktopHome(
            themeController: themeController,
            coreController: coreController,
          ),
        );
      },
    );
  }
}
