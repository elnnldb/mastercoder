import 'package:test/test.dart';
import 'package:m02_generics/lab_02_04_typedef_generics.dart';

void main() {
  test('convertWith', () {
    expect(convertWith(2, (x) => x * 5), 10);
  });

  test('readN', () {
    expect(readN({'n': 3}), 3);
    expect(() => readN(emptyJson()), throwsA(isA<FormatException>()));
  });
}
