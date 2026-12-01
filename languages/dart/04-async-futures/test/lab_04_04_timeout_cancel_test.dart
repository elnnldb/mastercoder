import 'package:test/test.dart';
import 'package:m04_async_futures/lab_04_04_timeout_cancel.dart';

void main() {
  test('withTimeoutFallback times out', () async {
    final r = await withTimeoutFallback(
      Future.delayed(const Duration(milliseconds: 50), () => 1),
      ms: 1,
      fallback: -1,
    );
    expect(r, -1);
  });

  test('withTimeoutFallback succeeds', () async {
    final r = await withTimeoutFallback(
      Future.value(7),
      ms: 50,
      fallback: -1,
    );
    expect(r, 7);
  });

  test('cancellableWork', () async {
    expect(await cancellableWork(() => false, 5), 5);
    expect(
      () => cancellableWork(() => true, 5),
      throwsA(isA<StateError>()),
    );
  });
}
