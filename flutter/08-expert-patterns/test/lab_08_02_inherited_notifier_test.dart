import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m08_expert_patterns/lab_08_02_inherited_notifier.dart';

void main() {
  testWidgets('08-02 InheritedNotifier', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: CounterScopeHost()));
    expect(find.text('0'), findsOneWidget);
    await tester.tap(find.byType(ElevatedButton));
    await tester.pump();
    expect(find.text('1'), findsOneWidget);
  });
}
