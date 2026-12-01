import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m02_state_fundamentals/lab_02_01_setstate_discipline.dart';

void main() {
  testWidgets('02-01 setState counter', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: CounterPage()));
    expect(find.text('0'), findsOneWidget);
    expect(find.text('x2=0'), findsOneWidget);
    await tester.tap(find.byIcon(Icons.add));
    await tester.pump();
    expect(find.text('1'), findsOneWidget);
    expect(find.text('x2=2'), findsOneWidget);
  });
}
