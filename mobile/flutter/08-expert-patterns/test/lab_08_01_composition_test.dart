import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m08_expert_patterns/lab_08_01_composition.dart';

void main() {
  testWidgets('08-01 composition loading', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: LoadingButton(loading: true, child: Text('Save')),
        ),
      ),
    );
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    // Material inserts AbsorbPointer(absorbing: false); assert *our* blocker.
    expect(
      find.byWidgetPredicate((w) => w is AbsorbPointer && w.absorbing),
      findsOneWidget,
    );

    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: LoadingButton(loading: false, child: Text('Save')),
        ),
      ),
    );
    expect(find.text('Save'), findsOneWidget);
    expect(find.byType(CircularProgressIndicator), findsNothing);
  });
}
