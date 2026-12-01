import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m07_testing/lab_07_03_golden_sketch.dart';

void main() {
  testWidgets('07-03 golden badge', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: Center(child: GoldenBadge(label: 'PRO')),
        ),
      ),
    );
    await expectLater(
      find.byType(GoldenBadge),
      matchesGoldenFile('goldens/golden_badge.png'),
    );
  });
}
