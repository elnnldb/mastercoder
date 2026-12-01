import 'package:test/test.dart';
import 'package:m17_security/lab_17_02_deep_link_validation.dart';
void main() {
  test('17-02', () {
    expect(isAllowedDeepLink(Uri.parse('https://app.example/items/1'), hosts: {'app.example'}, pathPrefixes: {'/items'}), isTrue);
    expect(isAllowedDeepLink(Uri.parse('https://app.example/redirect?next=https://evil'), hosts: {'app.example'}, pathPrefixes: {'/items'}), isFalse);
  });
}
