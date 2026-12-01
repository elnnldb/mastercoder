import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m06_performance/lab_06_02_repaint_boundary.dart';

void main() {
  testWidgets('06-02 has RepaintBoundary', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(home: Scaffold(body: BoundedBadge(label: 'x'))),
    );
    expect(find.byType(RepaintBoundary), findsWidgets);
    expect(find.text('x'), findsOneWidget);
  });
}
