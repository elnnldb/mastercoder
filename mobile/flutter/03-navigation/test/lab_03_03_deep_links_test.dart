import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:m03_navigation/lab_03_03_deep_links.dart';

void main() {
  test('03-03 parse', () {
    final ok = parseDeepLink(
      Uri.parse('https://app.example/items/42?ref=x'),
      allowedHosts: {'app.example'},
    );
    expect(ok!.path, '/items/42');
    expect(ok.query['ref'], 'x');
    expect(
      parseDeepLink(Uri.parse('https://evil.test/x'), allowedHosts: {'app.example'}),
      isNull,
    );
  });

  testWidgets('03-03 screen', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: DeepLinkScreen(
          uri: Uri.parse('https://app.example/items/1'),
          allowedHosts: {'app.example'},
        ),
      ),
    );
    expect(find.text('/items/1'), findsOneWidget);

    await tester.pumpWidget(
      MaterialApp(
        home: DeepLinkScreen(
          uri: Uri.parse('https://evil.test/x'),
          allowedHosts: {'app.example'},
        ),
      ),
    );
    expect(find.text('invalid'), findsOneWidget);
  });
}
