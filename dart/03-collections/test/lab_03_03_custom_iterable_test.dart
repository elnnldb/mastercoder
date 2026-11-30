import 'package:test/test.dart';
import 'package:m03_collections/lab_03_03_custom_iterable.dart';

void main() {
  test('IntRange iterates inclusively', () {
    expect(IntRange(1, 3).toList(), [1, 2, 3]);
  });

  test('empty when start > end', () {
    expect(IntRange(5, 2).toList(), isEmpty);
  });

  test('for-in works', () {
    var sum = 0;
    for (final n in IntRange(0, 2)) {
      sum += n;
    }
    expect(sum, 3);
  });
}
