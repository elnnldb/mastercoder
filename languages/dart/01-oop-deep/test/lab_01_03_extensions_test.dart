import 'package:test/test.dart';
import 'package:m01_oop_deep/lab_01_03_extensions.dart';

void main() {
  test('isBlank', () {
    expect('  '.isBlank, isTrue);
    expect('a'.isBlank, isFalse);
  });

  test('capitalize', () {
    expect('ada'.capitalize(), 'Ada');
    expect(''.capitalize(), '');
  });

  test('sum', () {
    expect([1, 2, 3].sum(), 6);
  });
}
