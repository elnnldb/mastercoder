/// Lab 15-01 — stale async after dispose / remount
///
/// **WHY:** Route pops mid-fetch → setState after dispose. Guard with mounted
/// (or cancel tokens) or crash reports spike.
///
/// **WORKED EXAMPLE:** Shows `loading` then value; dispose mid-flight ignores.
///
/// **HARD MODE:** Blank init/build; re-apply mounted gate blind.
import 'package:flutter/material.dart';

class FetchBadge extends StatefulWidget {
  const FetchBadge({super.key, required this.loader});
  final Future<String> Function() loader;

  @override
  State<FetchBadge> createState() => FetchBadgeState();
}

class FetchBadgeState extends State<FetchBadge> {
  String? value;
  bool loading = true;

  @override
  void initState() {
    super.initState();
    widget.loader().then((v) {
      if (!mounted) return;
      setState(() {
        value = v;
        loading = false;
      });
    });
  }

  @override
  Widget build(BuildContext context) {
    return Text(loading ? 'loading' : value!);
  }
}
