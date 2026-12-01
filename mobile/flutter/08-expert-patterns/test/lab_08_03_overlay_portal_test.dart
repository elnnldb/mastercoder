import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m08_expert_patterns/lab_08_03_overlay_portal.dart';

void main() {
  testWidgets('08-03 overlay show/hide', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: OverlayMenu())));
    await tester.tap(find.text('Show'));
    await tester.pump();
    expect(find.text('menu'), findsOneWidget);
    await tester.tap(find.text('Hide'));
    await tester.pump();
    expect(find.text('menu'), findsNothing);
  });
}
