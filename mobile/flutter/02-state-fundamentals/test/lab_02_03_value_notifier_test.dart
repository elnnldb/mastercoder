import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m02_state_fundamentals/lab_02_03_value_notifier.dart';

void main() {
  testWidgets('02-03 ValueListenableBuilder', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: NotifierCounter())));
    expect(find.text('n=0'), findsOneWidget);
    await tester.tap(find.byType(IconButton));
    await tester.pump();
    expect(find.text('n=1'), findsOneWidget);
  });

  testWidgets('02-03 dispose does not throw', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: NotifierCounter())));
    await tester.pumpWidget(const MaterialApp(home: SizedBox()));
  });
}
