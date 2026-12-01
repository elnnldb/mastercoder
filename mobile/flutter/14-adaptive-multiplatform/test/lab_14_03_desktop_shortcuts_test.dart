import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m14_adaptive_multiplatform/lab_14_03_desktop_shortcuts.dart';

void main() {
  test('14-03 menuBarExpected', () {
    expect(menuBarExpected(TargetPlatform.macOS), isTrue);
    expect(menuBarExpected(TargetPlatform.android), isFalse);
  });

  testWidgets('14-03 meta+N shortcut', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: ShortcutHost())));
    expect(find.text('news: 0'), findsOneWidget);

    await tester.sendKeyDownEvent(LogicalKeyboardKey.meta);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyN);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.meta);
    await tester.pump();
    expect(find.text('news: 1'), findsOneWidget);
  });
}
