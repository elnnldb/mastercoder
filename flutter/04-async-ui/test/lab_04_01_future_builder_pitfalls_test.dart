import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m04_async_ui/lab_04_01_future_builder_pitfalls.dart';

void main() {
  testWidgets('04-01 GlobalKey keeps future across rebuild', (tester) async {
    StableFuturePageState.createCount = 0;
    var loads = 0;
    final key = GlobalKey();

    Widget build() => MaterialApp(
          home: StableFuturePage(
            key: key,
            loader: () async {
              loads++;
              await Future<void>.delayed(const Duration(milliseconds: 1));
              return 'data';
            },
          ),
        );

    await tester.pumpWidget(build());
    await tester.pump(const Duration(milliseconds: 2));
    expect(find.text('data'), findsOneWidget);
    expect(loads, 1);
    expect(StableFuturePageState.createCount, 1);

    await tester.pumpWidget(build());
    await tester.pump();
    expect(loads, 1);
    expect(StableFuturePageState.createCount, 1);
  });
}
