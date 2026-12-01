/// Lab 03-01 — imperative Navigator
///
/// **WHY:** Imperative push/pop is still the floor for dialogs and one-off
/// flows. Miswiring context (wrong Navigator) loses back-stack and breaks
/// Android system-back in production.
///
/// **WORKED EXAMPLE:** Home → tap `Open detail` → `hello` → `Back` → Home.
///
/// **HARD MODE:** Blank push/pop wiring; re-solve with MaterialPageRoute blind.
import 'package:flutter/material.dart';

class NavDemoApp extends StatelessWidget {
  const NavDemoApp({super.key});

  @override
  Widget build(BuildContext context) {
    return const MaterialApp(home: HomePage());
  }
}

class HomePage extends StatelessWidget {
  const HomePage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Column(
        children: [
          const Text('Home'),
          TextButton(
            onPressed: () {
              Navigator.of(context).push(
                MaterialPageRoute<void>(
                  builder: (_) => const DetailPage(message: 'hello'),
                ),
              );
            },
            child: const Text('Open detail'),
          ),
        ],
      ),
    );
  }
}

class DetailPage extends StatelessWidget {
  const DetailPage({super.key, required this.message});
  final String message;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Column(
        children: [
          Text(message),
          TextButton(
            onPressed: () => Navigator.of(context).pop(),
            child: const Text('Back'),
          ),
        ],
      ),
    );
  }
}
