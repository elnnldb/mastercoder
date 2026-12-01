import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m05_keys_lifecycle/lab_05_02_global_key.dart';

void main() {
  testWidgets('05-02 GlobalKey FormState', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: Scaffold(body: ProfileForm())));
    await tester.tap(find.text('Submit'));
    await tester.pump();
    expect(find.text('submitted:'), findsNothing); // invalid

    await tester.enterText(find.byType(TextFormField), 'Ada');
    await tester.tap(find.text('Submit'));
    await tester.pump();
    expect(find.text('submitted: Ada'), findsOneWidget);
  });
}
