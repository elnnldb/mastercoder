import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m03_navigation/lab_03_01_imperative_navigator.dart';

void main() {
  testWidgets('03-01 push and pop', (tester) async {
    await tester.pumpWidget(const NavDemoApp());
    expect(find.text('Home'), findsOneWidget);
    await tester.tap(find.text('Open detail'));
    await tester.pumpAndSettle();
    expect(find.text('hello'), findsOneWidget);
    await tester.tap(find.text('Back'));
    await tester.pumpAndSettle();
    expect(find.text('Home'), findsOneWidget);
  });
}
