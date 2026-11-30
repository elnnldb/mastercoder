/// Lab 07-02 — async loading UI for pump tests
///
/// **WHY:** Async UI tests fail when Futures are recreated or when you forget
/// `pump` after completion. Stable Future + FutureBuilder is the pattern.
///
/// **WORKED EXAMPLE:** Waiting → `'loading'`; complete `'Ada'` → Text Ada.
///
/// **HARD MODE:** Blank init/build; pass Completer-driven pump test blind.
import 'package:flutter/material.dart';

class AsyncProfile extends StatefulWidget {
  const AsyncProfile({super.key, required this.load});
  final Future<String> Function() load;

  @override
  State<AsyncProfile> createState() => AsyncProfileState();
}

class AsyncProfileState extends State<AsyncProfile> {
  late final Future<String> future;

  @override
  void initState() {
    super.initState();
    future = widget.load();
  }

  @override
  Widget build(BuildContext context) {
    return FutureBuilder<String>(
      future: future,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Text('loading');
        }
        return Text(snapshot.data ?? '');
      },
    );
  }
}
