import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m06_performance/lab_06_03_list_virtualization.dart';

void main() {
  testWidgets('06-03 builder virtualizes', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(body: SizedBox(height: 200, child: HugeList(itemCount: 1000))),
      ),
    );
    expect(find.text('#0'), findsOneWidget);
    // Far items not built yet
    expect(find.text('#999'), findsNothing);
    expect(find.byType(Text).evaluate().length, lessThan(50));
  });
}
