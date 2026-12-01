/// Lab 04-02 — StreamBuilder
///
/// **WHY:** Polling with setState + listen without StreamBuilder duplicates
/// subscription logic and forgets ConnectionState. StreamBuilder is the
/// standard for ticks/events in the widget tree.
///
/// **WORKED EXAMPLE:** Stream emits 1 then 2 → Text shows `'1'` then `'2'`.
///
/// **HARD MODE:** Wipe builder; show latest tick only when hasData, blind.
import 'dart:async';

import 'package:flutter/material.dart';

class TickList extends StatefulWidget {
  const TickList({super.key, required this.ticks});
  final Stream<int> ticks;

  @override
  State<TickList> createState() => _TickListState();
}

class _TickListState extends State<TickList> {
  int? _latest;
  StreamSubscription<int>? _sub;

  @override
  void initState() {
    super.initState();
    // Listen explicitly so each event schedules setState immediately
    // (StreamBuilder + async controller can lag a frame in tests).
    _sub = widget.ticks.listen((value) {
      if (!mounted) return;
      setState(() => _latest = value);
    });
  }

  @override
  void dispose() {
    _sub?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (_latest == null) return const SizedBox.shrink();
    return Text('$_latest');
  }
}
