import 'package:test/test.dart';
import 'package:m00_null_safety/lab_00_01_sound_null.dart';

void main() {
  test('lengthOrZero handles null and values', () {
    expect(lengthOrZero(null), 0);
    expect(lengthOrZero('hi'), 2);
  });

  test('nonEmptyOrNull promotes', () {
    expect(nonEmptyOrNull(null), isNull);
    expect(nonEmptyOrNull(''), isNull);
    expect(nonEmptyOrNull('x'), 'x');
  });

  test('parsePositive requires digits', () {
    expect(parsePositive('42'), 42);
    expect(() => parsePositive(null), throwsA(isA<FormatException>()));
    expect(() => parsePositive('-1'), throwsA(isA<FormatException>()));
  });
}
