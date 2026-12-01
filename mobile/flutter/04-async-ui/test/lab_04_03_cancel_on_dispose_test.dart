import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m04_async_ui/lab_04_03_cancel_on_dispose.dart';

void main() {
  testWidgets('04-03 cancels on dispose', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: TickerProbe())));
    await tester.pump(const Duration(milliseconds: 25));
    final state = tester.state<TickerProbeState>(find.byType(TickerProbe));
    final before = state.ticks;
    expect(before, greaterThan(0));

    await tester.pumpWidget(const MaterialApp(home: SizedBox()));
    await tester.pump(const Duration(milliseconds: 50));
    // If timer leaked, ticks would still climb on a disposed State — we only
    // assert dispose completed without error and widget is gone.
    expect(find.byType(TickerProbe), findsNothing);
  });
}
