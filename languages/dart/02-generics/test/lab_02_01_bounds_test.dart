import 'package:test/test.dart';
import 'package:m02_generics/lab_02_01_bounds.dart';

void main() {
  test('maxOf', () {
    expect(maxOf(1, 3), 3);
    expect(maxOf('a', 'b'), 'b');
  });

  test('Box.map', () {
    expect(Box(2).map((x) => x * 3).value, 6);
  });
}
