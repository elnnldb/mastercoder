/// Lab 04-01 — FutureBuilder with stable Future (created once in State)
///
/// **WHY:** `FutureBuilder(future: fetch())` inside build recreates the Future
/// every rebuild → spinner storms and duplicate network. Store the Future in
/// State (or memoize) once.
///
/// **WORKED EXAMPLE:** GlobalKey keeps State; `createCount`/`loads` stay 1
/// across parent rebuild; UI shows `'data'`.
///
/// **HARD MODE:** Blank initState/build; fix the recreate footgun blind.
import 'package:flutter/material.dart';

class StableFuturePage extends StatefulWidget {
  const StableFuturePage({super.key, required this.loader});
  final Future<String> Function() loader;

  @override
  State<StableFuturePage> createState() => StableFuturePageState();
}

class StableFuturePageState extends State<StableFuturePage> {
  late final Future<String> future;
  static int createCount = 0;

  @override
  void initState() {
    super.initState();
    createCount++;
    // Assign once — never call loader() from build.
    future = widget.loader();
  }

  @override
  Widget build(BuildContext context) {
    return FutureBuilder<String>(
      future: future,
      builder: (context, snapshot) {
        if (snapshot.hasData) return Text(snapshot.data!);
        return const CircularProgressIndicator();
      },
    );
  }
}
