import 'package:test/test.dart';
import 'package:m00_null_safety/lab_00_04_typedefs_fn.dart';

void main() {
  test('mapList', () {
    expect(mapList([1, 2], (x) => x * 2), [2, 4]);
  });

  test('filterList', () {
    expect(filterList([1, 2, 3, 4], (x) => x.isEven), [2, 4]);
  });

  test('composeFn', () {
    final fn = composeFn<int, int, String>((n) => 'n=$n', (x) => x + 1);
    expect(fn(1), 'n=2');
  });
}
