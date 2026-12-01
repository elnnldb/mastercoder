import 'package:test/test.dart';
import 'package:m00_null_safety/lab_00_03_records_patterns.dart';

void main() {
  test('minMax', () {
    expect(minMax([3, 1, 4]), (1, 4));
  });

  test('formatPerson', () {
    expect(formatPerson((name: 'Ada', age: 36)), 'Ada:36');
  });

  test('coerceInt', () {
    expect(coerceInt(7), 7);
    expect(coerceInt('9'), 9);
    expect(() => coerceInt(true), throwsA(isA<FormatException>()));
  });
}
