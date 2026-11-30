import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('StudioDestination Enum Tests', () {
    test('All 15 studios exist with valid metadata', () {
      expect(StudioDestination.values.length, equals(15));

      final ids = <String>{};
      for (final dest in StudioDestination.values) {
        expect(dest.id, isNotEmpty);
        expect(dest.title, isNotEmpty);
        expect(dest.shortName, isNotEmpty);
        expect(dest.description, isNotEmpty);
        expect(dest.icon, isNotNull);
        expect(ids.contains(dest.id), isFalse, reason: 'Duplicate ID: ${dest.id}');
        ids.add(dest.id);
      }

      expect(StudioDestination.settings.isSettings, isTrue);
      expect(StudioDestination.workspace.isSettings, isFalse);
    });
  });

  group('StudioRail Widget Tests', () {
    testWidgets('Renders all 14 studios with brand title', (tester) async {
      StudioDestination selected = StudioDestination.workspace;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioRail(
              selectedDestination: selected,
              onDestinationSelected: (dest) => selected = dest,
              badgeCounts: const {
                StudioDestination.history: 3,
              },
            ),
          ),
        ),
      );

      // Verify Brand Header
      expect(find.text('FileFusion'), findsOneWidget);
      expect(find.text('Universal Platform'), findsOneWidget);

      // Verify 14 studios rendered (e.g. Workspace, Convert, Compress, etc.)
      expect(find.text('Home'), findsOneWidget);
      expect(find.text('Convert'), findsOneWidget);
      expect(find.text('Compress'), findsOneWidget);
      expect(find.text('PDF'), findsOneWidget);
      expect(find.text('Image'), findsOneWidget);

      // Verify badge count
      await tester.scrollUntilVisible(find.text('History'), 100);
      expect(find.text('3'), findsOneWidget);

      // Scroll to Settings and verify
      await tester.scrollUntilVisible(find.text('Settings'), 100);
      expect(find.text('Settings'), findsOneWidget);

      // Tap on PDF studio
      await tester.scrollUntilVisible(find.text('PDF'), -100);
      await tester.tap(find.text('PDF'));
      await tester.pumpAndSettle();
      expect(selected, equals(StudioDestination.pdf));
    });

    testWidgets('Collapsed mode renders compact rail', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioRail(
              selectedDestination: StudioDestination.workspace,
              onDestinationSelected: (_) {},
              isCollapsed: true,
            ),
          ),
        ),
      );

      // Brand text shouldn't be rendered in collapsed mode
      expect(find.text('FileFusion'), findsNothing);
      expect(find.text('Universal Platform'), findsNothing);
      // Icons should still be rendered
      expect(find.byIcon(Icons.space_dashboard_rounded), findsOneWidget);
    });
  });

  group('StudioAppBar Widget Tests', () {
    testWidgets('Renders title, search pill, core indicator, and theme button', (tester) async {
      bool paletteOpened = false;
      bool themeToggled = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            appBar: StudioAppBar(
              currentDestination: StudioDestination.compress,
              onOpenCommandPalette: () => paletteOpened = true,
              onToggleTheme: () => themeToggled = true,
              isCoreReady: true,
            ),
          ),
        ),
      );

      // Verify Studio Title and Icon
      expect(find.text(StudioDestination.compress.title), findsOneWidget);
      expect(find.byIcon(StudioDestination.compress.icon), findsOneWidget);

      // Verify Search Pill
      expect(find.text('Search...'), findsOneWidget);
      expect(find.text('Ctrl+K'), findsOneWidget);

      // Verify Core Readiness Indicator
      expect(find.text('Ready'), findsOneWidget);

      // Tap Search Pill
      await tester.tap(find.text('Search...'));
      expect(paletteOpened, isTrue);

      // Tap Theme Toggle
      await tester.tap(find.byTooltip('Toggle Theme'));
      expect(themeToggled, isTrue);
    });

    testWidgets('Displays Offline when isCoreReady is false', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            appBar: StudioAppBar(
              currentDestination: StudioDestination.workspace,
              onOpenCommandPalette: () {},
              onToggleTheme: () {},
              isCoreReady: false,
            ),
          ),
        ),
      );

      expect(find.text('Offline'), findsOneWidget);
    });
  });
}
