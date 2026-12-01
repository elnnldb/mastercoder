import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m00_widget_tree/lab_00_01_widget_element_render.dart';

void main() {
  testWidgets('00-01 same key reuses State across label change', (tester) async {
    final key = GlobalKey();

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: IdentityCounter(key: key, label: 'A'),
        ),
      ),
    );

    expect(find.text('A: 0'), findsOneWidget);
    await tester.tap(find.byType(FloatingActionButton));
    await tester.pump();
    expect(find.text('A: 1'), findsOneWidget);

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: IdentityCounter(key: key, label: 'B'),
        ),
      ),
    );
    expect(find.text('B: 1'), findsOneWidget);
  });

  testWidgets('00-01 new key resets State', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(body: IdentityCounter(key: ValueKey(1), label: 'A')),
      ),
    );
    await tester.tap(find.byType(FloatingActionButton));
    await tester.pump();

    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(body: IdentityCounter(key: ValueKey(2), label: 'A')),
      ),
    );
    expect(find.text('A: 0'), findsOneWidget);
  });
}
