import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m06_performance/lab_06_01_rebuild_scope.dart';

void main() {
  testWidgets('06-01 TitleView ignores tick', (tester) async {
    final model = AppModel();
    TitleView.buildCount = 0;
    await tester.pumpWidget(MaterialApp(home: Scaffold(body: TickHost(model: model))));
    final buildsAfterMount = TitleView.buildCount;
    expect(find.text('Hello'), findsOneWidget);

    await tester.tap(find.text('tick'));
    await tester.pump();
    expect(TitleView.buildCount, buildsAfterMount);

    model.title.value = 'Hi';
    await tester.pump();
    expect(find.text('Hi'), findsOneWidget);
    expect(TitleView.buildCount, greaterThan(buildsAfterMount));
    model.dispose();
  });
}
