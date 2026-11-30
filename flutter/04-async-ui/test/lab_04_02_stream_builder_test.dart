import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m04_async_ui/lab_04_02_stream_builder.dart';

void main() {
  testWidgets('04-02 StreamBuilder', (tester) async {
    final controller = StreamController<int>();
    await tester.pumpWidget(
      MaterialApp(home: Scaffold(body: TickList(ticks: controller.stream))),
    );
    controller.add(1);
    await tester.pump();
    expect(find.text('1'), findsOneWidget);
    controller.add(2);
    // Flush stream microtask + the setState frame it schedules.
    await tester.pump();
    await tester.pump();
    expect(find.text('2'), findsOneWidget);
    await controller.close();
  });
}
