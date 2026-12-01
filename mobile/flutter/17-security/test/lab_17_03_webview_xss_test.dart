import 'package:test/test.dart';
import 'package:m17_security/lab_17_03_webview_xss.dart';
void main() {
  test('17-03', () {
    expect(allowWebViewNavigation(Uri.parse('https://help.example/x'), allowedHosts: {'help.example'}, jsEnabled: false), isTrue);
    expect(allowWebViewNavigation(Uri.parse('https://evil.test'), allowedHosts: {'help.example'}, jsEnabled: true), isFalse);
    expect(xssHygiene('<p>hi</p><script>alert(1)</script>'), '<p>hi</p>');
  });
}
