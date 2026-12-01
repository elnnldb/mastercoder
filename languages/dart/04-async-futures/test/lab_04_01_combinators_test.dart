import 'package:test/test.dart';
import 'package:m04_async_futures/lab_04_01_combinators.dart';

void main() {
  test('sumAll', () async {
    expect(await sumAll([delayedValue(1), delayedValue(2)]), 3);
  });

  test('firstOf', () async {
    expect(
      await firstOf([
        delayedValue(9, ms: 30),
        delayedValue(1, ms: 1),
      ]),
      1,
    );
  });

  test('successfulOnly', () async {
    final r = await successfulOnly<int>([
      Future.value(1),
      Future.error('boom'),
      Future.value(3),
    ]);
    expect(r, [1, 3]);
  });
}
