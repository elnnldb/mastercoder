import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m03_navigation/lab_03_02_router_declarative.dart';

void main() {
  testWidgets('03-02 named routes', (tester) async {
    await tester.pumpWidget(const NamedRoutesApp());
    expect(find.text('Home'), findsOneWidget);
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    expect(find.text('Settings'), findsWidgets);
  });

  testWidgets('03-02 unknown route 404', (tester) async {
    await tester.pumpWidget(const NamedRoutesApp(initialRoute: '/nope'));
    await tester.pumpAndSettle();
    expect(find.text('404'), findsOneWidget);
  });
}
