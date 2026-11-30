import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m15_production_issues/lab_15_01_stale_async.dart';

void main() {
  testWidgets('15-01 shows data when mounted', (tester) async {
    final c = Completer<String>();
    await tester.pumpWidget(
      MaterialApp(home: Scaffold(body: FetchBadge(loader: () => c.future))),
    );
    expect(find.text('loading'), findsOneWidget);
    c.complete('ok');
    await tester.pump();
    expect(find.text('ok'), findsOneWidget);
  });

  testWidgets('15-01 ignores after dispose', (tester) async {
    final c = Completer<String>();
    await tester.pumpWidget(
      MaterialApp(home: Scaffold(body: FetchBadge(loader: () => c.future))),
    );
    await tester.pumpWidget(const MaterialApp(home: SizedBox()));
    c.complete('late');
    await tester.pump();
    expect(find.byType(FetchBadge), findsNothing);
  });
}
