/// Lab 00-03 — BuildContext / mounted after await
///
/// **WHY:** Calling `setState` after a route pop mid-fetch crashes with
/// “setState() called after dispose()”. Production: every `await` that touches
/// UI must gate on `mounted` (or cancel the work).
///
/// **WORKED EXAMPLE:** Completing while mounted shows `'ok'`. Completing after
/// dispose must not throw; [lastValue] stays null.
///
/// **HARD MODE:** Blank `start`/`build`; re-solve mounted gating blind in 48h.
import 'package:flutter/material.dart';

class SafeLoader extends StatefulWidget {
  const SafeLoader({super.key, required this.load});

  final Future<String> Function() load;

  @override
  State<SafeLoader> createState() => SafeLoaderState();
}

class SafeLoaderState extends State<SafeLoader> {
  String? lastValue;
  bool loading = false;

  Future<void> start() async {
    setState(() => loading = true);
    final value = await widget.load();
    // BuildContext / State are invalid after unmount — never setState blind.
    if (!mounted) return;
    setState(() {
      lastValue = value;
      loading = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        if (lastValue != null) Text(lastValue!),
        ElevatedButton(
          onPressed: loading ? null : start,
          child: const Text('Load'),
        ),
      ],
    );
  }
}
