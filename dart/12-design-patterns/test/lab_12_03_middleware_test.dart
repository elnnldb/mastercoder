import 'package:test/test.dart';
import 'package:m12_design_patterns/lab_12_03_middleware.dart';

void main() {
  test('middleware chain', () {
    final h = composeMiddleware([
      prefix('A'),
      prefix('B'),
    ], (r) => '[$r]');
    expect(h('x'), '[BAx]');
  });
}
