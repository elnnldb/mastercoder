import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m07_testing/lab_07_02_async_ui_test.dart';

void main() {
  testWidgets('07-02 async pump', (tester) async {
    final c = Completer<String>();
    await tester.pumpWidget(
      MaterialApp(home: Scaffold(body: AsyncProfile(load: () => c.future))),
    );
    expect(find.text('loading'), findsOneWidget);
    c.complete('Ada');
    await tester.pump();
    expect(find.text('Ada'), findsOneWidget);
  });
}
