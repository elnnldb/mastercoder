/// Lab 04-03 — cancel Timer / subscription on dispose
///
/// **WHY:** Periodic timers that outlive the route keep calling setState on a
/// disposed State (crash) or leak CPU in background. Cancel what you own.
///
/// **WORKED EXAMPLE:** Ticks climb while mounted; after unmount, dispose
/// completes without error and widget is gone.
///
/// **HARD MODE:** Blank timer lifecycle; prove cancel-on-dispose blind.
import 'dart:async';

import 'package:flutter/material.dart';

class TickerProbe extends StatefulWidget {
  const TickerProbe({super.key});

  @override
  State<TickerProbe> createState() => TickerProbeState();
}

class TickerProbeState extends State<TickerProbe> {
  int ticks = 0;
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(const Duration(milliseconds: 10), (_) {
      if (!mounted) return;
      setState(() => ticks++);
    });
  }

  @override
  void dispose() {
    _timer?.cancel();
    _timer = null;
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Text('$ticks');
  }
}
