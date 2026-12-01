/// Lab 03-02 — named routes / onGenerateRoute
///
/// **WHY:** Named routes are the bridge to deep links and web URLs. Unknown
/// paths must 404 deliberately — silent fallback to home hides broken links.
///
/// **WORKED EXAMPLE:** `/` → Home + Settings button; `/settings` → Settings;
/// `/nope` → Text('404').
///
/// **HARD MODE:** Wipe onGenerateRoute; handle known + unknown blind.
import 'package:flutter/material.dart';

class NamedRoutesApp extends StatelessWidget {
  const NamedRoutesApp({super.key, this.initialRoute = '/'});
  final String initialRoute;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      initialRoute: initialRoute,
      onGenerateRoute: onGenerateRoute,
    );
  }
}

Route<dynamic> onGenerateRoute(RouteSettings settings) {
  switch (settings.name) {
    case '/':
      return MaterialPageRoute<void>(
        settings: settings,
        builder: (_) => Scaffold(
          body: Column(
            children: [
              const Text('Home'),
              Builder(
                builder: (context) => TextButton(
                  onPressed: () => Navigator.of(context).pushNamed('/settings'),
                  child: const Text('Settings'),
                ),
              ),
            ],
          ),
        ),
      );
    case '/settings':
      return MaterialPageRoute<void>(
        settings: settings,
        builder: (_) => const Scaffold(body: Text('Settings')),
      );
    default:
      return MaterialPageRoute<void>(
        settings: settings,
        builder: (_) => const Scaffold(body: Text('404')),
      );
  }
}
