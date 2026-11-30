import 'package:test/test.dart';
import 'package:m02_generics/lab_02_02_generic_methods.dart';

void main() {
  test('firstOrNull', () {
    expect(firstOrNull<int>([]), isNull);
    expect(firstOrNull([9]), 9);
  });

  test('zip', () {
    expect(zip([1, 2], ['a', 'b', 'c']), [(1, 'a'), (2, 'b')]);
  });

  test('id', () {
    expect(id(true), isTrue);
  });
}
