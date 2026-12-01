import 'package:test/test.dart';
import 'package:m03_collections/lab_03_01_list_map_set.dart';

void main() {
  test('wordCount', () {
    expect(wordCount(['a', 'b', 'a']), {'a': 2, 'b': 1});
  });

  test('sortedIntersection', () {
    expect(sortedIntersection({1, 3, 5}, {3, 5, 7}), [3, 5]);
  });

  test('uniquePreserveOrder', () {
    expect(uniquePreserveOrder([1, 2, 1, 3, 2]), [1, 2, 3]);
  });
}
