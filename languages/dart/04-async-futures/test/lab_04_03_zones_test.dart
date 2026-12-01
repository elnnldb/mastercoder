import 'dart:async';
import 'package:test/test.dart';
import 'package:m04_async_futures/lab_04_03_zones.dart';

void main() {
  test('captureZoneErrors', () async {
    final errors = await captureZoneErrors(() async {
      scheduleMicrotask(() => throw StateError('z'));
      await Future.delayed(Duration.zero);
    });
    expect(errors, isNotEmpty);
    expect(errors.first, isA<StateError>());
  });

  test('withZoneValue', () {
    const key = #trace;
    final v = withZoneValue(key, 'abc', () => Zone.current[key]);
    expect(v, 'abc');
  });
}
