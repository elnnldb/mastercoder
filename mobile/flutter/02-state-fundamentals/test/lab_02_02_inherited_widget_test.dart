import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m02_state_fundamentals/lab_02_02_inherited_widget.dart';

void main() {
  testWidgets('02-02 InheritedWidget notifies', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: CountScopeHost()));
    expect(find.text('count: 0'), findsOneWidget);
    await tester.tap(find.byType(ElevatedButton));
    await tester.pump();
    expect(find.text('count: 1'), findsOneWidget);
  });
}
