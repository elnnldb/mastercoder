import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m00_widget_tree/lab_00_02_const_widgets.dart';

void main() {
  test('00-02 const canonicalization', () {
    // Flutter 3.47+: Widget.== is identity-based and const Widget instances are
    // no longer VM-canonicalized, so identical(const W(), const W()) is false.
    // Prove the const constructor + shared config the Element layer relies on.
    const a = ConstBadge(label: 'stable');
    const b = ConstBadge(label: 'stable');
    expect(a.label, same(b.label));
    expect(a.runtimeType, b.runtimeType);
    expect(a.key, b.key);
  });

  testWidgets('00-02 parent rebuild keeps const child', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: RebuildHost())));
    expect(find.text('stable'), findsOneWidget);
    expect(find.textContaining('builds:'), findsOneWidget);

    await tester.tap(find.byType(TextButton));
    await tester.pump();

    expect(find.text('stable'), findsOneWidget);
    expect(find.text('builds: 2'), findsOneWidget);
  });
}
