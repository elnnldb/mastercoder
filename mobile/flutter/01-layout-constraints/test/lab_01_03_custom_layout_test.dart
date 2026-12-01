import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m01_layout_constraints/lab_01_03_custom_layout.dart';

void main() {
  testWidgets('01-03 corners', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: SizedBox(
            width: 200,
            height: 100,
            child: CornerLayout(childSize: 20),
          ),
        ),
      ),
    );
    final start = tester.getTopLeft(find.byKey(const ValueKey('start')));
    final end = tester.getTopLeft(find.byKey(const ValueKey('end')));
    expect(start, Offset.zero);
    expect(end, const Offset(180, 80));
  });
}
