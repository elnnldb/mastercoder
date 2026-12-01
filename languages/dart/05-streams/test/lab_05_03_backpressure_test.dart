import 'dart:async';
import 'package:test/test.dart';
import 'package:m05_streams/lab_05_03_backpressure.dart';

void main() {
  test('controlledEmit delivers all', () async {
    expect(await controlledEmit([1, 2, 3]).toList(), [1, 2, 3]);
  });

  test('syncController is sync', () {
    final c = syncController();
    final seen = <int>[];
    c.stream.listen(seen.add);
    c.add(1);
    expect(seen, [1]);
    c.close();
  });
}
