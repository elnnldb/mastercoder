import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m00_widget_tree/lab_00_03_build_context_rules.dart';

void main() {
  testWidgets('00-03 sets value when still mounted', (tester) async {
    final completer = Completer<String>();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SafeLoader(load: () => completer.future),
        ),
      ),
    );

    await tester.tap(find.byType(ElevatedButton));
    await tester.pump();
    completer.complete('ok');
    await tester.pump();
    expect(find.text('ok'), findsOneWidget);
  });

  testWidgets('00-03 ignores result after dispose', (tester) async {
    final completer = Completer<String>();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SafeLoader(load: () => completer.future),
        ),
      ),
    );
    await tester.tap(find.byType(ElevatedButton));
    await tester.pump();

    await tester.pumpWidget(const MaterialApp(home: SizedBox()));
    completer.complete('late');
    await tester.pump();
    // No crash; widget gone
    expect(find.byType(SafeLoader), findsNothing);
  });
}
