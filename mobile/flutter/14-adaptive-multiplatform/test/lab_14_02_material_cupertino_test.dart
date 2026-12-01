import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m14_adaptive_multiplatform/lab_14_02_material_cupertino.dart';

void main() {
  test('14-02 chooseKit', () {
    expect(chooseKit(platform: TargetPlatform.iOS, forceMaterial: false), UiKit.cupertino);
    expect(chooseKit(platform: TargetPlatform.android, forceMaterial: false), UiKit.material);
    expect(chooseKit(platform: TargetPlatform.iOS, forceMaterial: true), UiKit.material);
    expect(chooseKit(platform: TargetPlatform.macOS, forceMaterial: false), UiKit.cupertino);
  });

  testWidgets('14-02 widgets', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: AdaptiveActionButton(
            platform: TargetPlatform.iOS,
            forceMaterial: false,
            label: 'Go',
            onPressed: () {},
          ),
        ),
      ),
    );
    expect(find.byType(CupertinoButton), findsOneWidget);

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: AdaptiveActionButton(
            platform: TargetPlatform.android,
            forceMaterial: false,
            label: 'Go',
            onPressed: () {},
          ),
        ),
      ),
    );
    expect(find.byType(ElevatedButton), findsOneWidget);
  });
}
