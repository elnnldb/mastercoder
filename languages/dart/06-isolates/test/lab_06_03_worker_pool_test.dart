import 'package:test/test.dart';
import 'package:m06_isolates/lab_06_03_worker_pool.dart';

void main() {
  test('mapPool preserves order', () async {
    final r = await mapPool<int, int>(
      [1, 2, 3, 4],
      (x) => x * 10,
      concurrency: 2,
    );
    expect(r, [10, 20, 30, 40]);
  });
}
