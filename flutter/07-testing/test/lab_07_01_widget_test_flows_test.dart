import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m07_testing/lab_07_01_widget_test_flows.dart';

void main() {
  testWidgets('07-01 tap and enterText', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: TestableCounter())));
    expect(find.text('0'), findsOneWidget);

    await tester.tap(find.byIcon(Icons.add));
    await tester.pump();
    expect(find.text('1'), findsOneWidget);

    await tester.enterText(find.byKey(const ValueKey('name')), 'Ada');
    await tester.pump();
    expect(find.text('Hello Ada'), findsOneWidget);
  });
}
