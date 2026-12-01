import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m14_adaptive_multiplatform/lab_14_01_breakpoints.dart';

void main() {
  test('14-01 navForWidth', () {
    expect(navForWidth(390), NavForm.bottomBar);
    expect(navForWidth(800), NavForm.rail);
    expect(navForWidth(1200), NavForm.drawer);
  });

  testWidgets('14-01 AdaptiveChrome', (tester) async {
    // Default test surface is 800px wide; widen so 1200px SizedBox is not clamped.
    await tester.binding.setSurfaceSize(const Size(1400, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    Future<void> pumpWidth(double w) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(width: w, height: 100, child: const AdaptiveChrome()),
            ),
          ),
        ),
      );
    }

    await pumpWidth(390);
    expect(find.text('bottomBar'), findsOneWidget);
    await pumpWidth(800);
    expect(find.text('rail'), findsOneWidget);
    await pumpWidth(1200);
    expect(find.text('drawer'), findsOneWidget);
  });
}
