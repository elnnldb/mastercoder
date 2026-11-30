import 'package:test/test.dart';
import 'package:m16_toolchain_pub/lab_16_03_lints_analyzer.dart';

void main() {
  test('recommended', () {
    final r = recommended();
    expect(r.isEnabled('strict-casts'), isTrue);
    expect(r.isEnabled('avoid_print'), isTrue);
    expect(r.isEnabled('prefer_const_constructors'), isTrue);
  });

  test('enable/disable', () {
    final r = recommended().disable('avoid_print').enable('public_member_api_docs');
    expect(r.isEnabled('avoid_print'), isFalse);
    expect(r.isEnabled('public_member_api_docs'), isTrue);
  });
}
