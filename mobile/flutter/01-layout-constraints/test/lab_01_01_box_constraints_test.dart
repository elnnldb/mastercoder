import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m01_layout_constraints/lab_01_01_box_constraints.dart';

void main() {
  test('01-01 constraint math', () {
    const tight = BoxConstraintsModel(minWidth: 100, maxWidth: 100, minHeight: 40, maxHeight: 40);
    expect(tight.isTight, isTrue);
    expect(tight.constrain(999, 999), (100.0, 40.0));
    const loose = BoxConstraintsModel(minWidth: 0, maxWidth: double.infinity, minHeight: 0, maxHeight: 100);
    expect(loose.isUnboundedWidth, isTrue);
    expect(loose.constrain(50, 200), (50.0, 100.0));
    expect(passDown(parentMaxWidth: 200, expandChild: true).isTight, isTrue);
    expect(passDown(parentMaxWidth: 200, expandChild: false).minWidth, 0);
  });

  testWidgets('01-01 TightBox forces size', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: Center(
            child: TightBox(
              size: 48,
              child: ColoredBox(color: Colors.red),
            ),
          ),
        ),
      ),
    );
    // MaterialApp may insert its own ColoredBox; target the lab child.
    final box = tester.getSize(
      find.descendant(of: find.byType(TightBox), matching: find.byType(ColoredBox)),
    );
    expect(box, const Size(48, 48));
  });
}
