import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m05_keys_lifecycle/lab_05_03_dispose_cleanup.dart';

void main() {
  testWidgets('05-03 dispose cleanup', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: DisposableField())));
    final state = tester.state<DisposableFieldState>(find.byType(DisposableField));
    await tester.pumpWidget(const MaterialApp(home: SizedBox()));
    expect(state.disposedCleanly, isTrue);
  });
}
