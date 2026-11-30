/// Lab 00-02 — const widgets
///
/// **WHY:** Without `const`, every parent rebuild allocates a fresh child Widget.
/// That burns CPU and defeats Element short-circuiting. In large trees this is a
/// silent jank tax, not a style preference.
///
/// **WORKED EXAMPLE:** `identical(const ConstBadge(label: 'stable'), …)` is true.
/// Parent bumps `builds: 2` via TextButton; badge text stays `'stable'`.
///
/// **HARD MODE:** Wipe `build` bodies; recreate const canonicalization blind in 48h.
import 'package:flutter/material.dart';

class ConstBadge extends StatelessWidget {
  // const constructor is required for canonicalization across rebuilds.
  const ConstBadge({super.key, required this.label});

  final String label;

  @override
  Widget build(BuildContext context) {
    return Text(label);
  }
}

class RebuildHost extends StatefulWidget {
  const RebuildHost({super.key});

  @override
  State<RebuildHost> createState() => RebuildHostState();
}

class RebuildHostState extends State<RebuildHost> {
  int builds = 0;

  @override
  Widget build(BuildContext context) {
    // Track rebuilds so the test can prove the parent did rebuild.
    builds++;
    return Column(
      children: [
        Text('builds: $builds'),
        TextButton(
          onPressed: () => setState(() {}),
          child: const Text('bump'),
        ),
        // Same const instance → Element can skip updating the badge subtree.
        const ConstBadge(label: 'stable'),
      ],
    );
  }
}
