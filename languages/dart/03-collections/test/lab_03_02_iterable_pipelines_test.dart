import 'package:test/test.dart';
import 'package:m03_collections/lab_03_02_iterable_pipelines.dart';

void main() {
  test('sumEvenSquares', () {
    expect(sumEvenSquares([1, 2, 3, 4]), 20); // 4+16
  });

  test('flattenOnce', () {
    expect(flattenOnce([[1], [2, 3]]), [1, 2, 3]);
  });

  test('groupBy', () {
    expect(groupBy(['aa', 'b', 'cc'], (s) => s.length), {
      2: ['aa', 'cc'],
      1: ['b'],
    });
  });
}
