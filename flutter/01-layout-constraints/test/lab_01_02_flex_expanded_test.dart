import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m01_layout_constraints/lab_01_02_flex_expanded.dart';

void main() {
  test('01-02 flex math', () {
    expect(flexDistribute(mainAxis: 300, flexes: [1, 2]), [100.0, 200.0]);
    expect(flexDistribute(mainAxis: 100, flexes: [0, 1], base: 20), [20.0, 80.0]);
  });

  testWidgets('01-02 Expanded sizes', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: SizedBox(width: 300, height: 40, child: FlexSplitRow()),
        ),
      ),
    );
    expect(tester.getSize(find.byKey(const ValueKey('left'))).width, 100);
    expect(tester.getSize(find.byKey(const ValueKey('right'))).width, 200);
  });
}
