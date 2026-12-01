import 'package:test/test.dart';
import 'package:m14_xp_testing/lab_14_02_refactor_under_tests.dart';

void main() {
  test('sums positives', () {
    expect(messyTotal([1, -2, 3, 0]), 4);
  });

  test('empty after filter throws', () {
    expect(() => messyTotal([-1, 0]), throwsA(isA<ArgumentError>()));
  });
}
