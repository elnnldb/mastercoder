import 'package:test/test.dart';
import 'package:m03_collections/lab_03_04_collection_literals.dart';

void main() {
  test('buildList', () {
    expect(
      buildList(includeZero: true, extra: [9], n: 2),
      [0, 9, 1, 4],
    );
    expect(
      buildList(includeZero: false, extra: [], n: 1),
      [1],
    );
  });

  test('buildMap', () {
    expect(
      buildMap(kind: 'user', admin: true, extra: {'id': 1}),
      {'kind': 'user', 'role': 'admin', 'id': 1},
    );
  });
}
