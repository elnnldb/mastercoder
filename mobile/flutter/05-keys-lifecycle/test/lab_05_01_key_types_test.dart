import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m05_keys_lifecycle/lab_05_01_key_types.dart';

void main() {
  testWidgets('05-01 ValueKey preserves text on reorder', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(home: Scaffold(body: ReorderDemo(swapped: false))),
    );
    await tester.enterText(find.byType(TextField).first, 'alpha');
    await tester.pump();

    await tester.pumpWidget(
      const MaterialApp(home: Scaffold(body: ReorderDemo(swapped: true))),
    );
    await tester.pump();

    // Field 'a' moved but kept its text via ValueKey('a')
    expect(find.widgetWithText(TextField, 'alpha'), findsOneWidget);
  });
}
