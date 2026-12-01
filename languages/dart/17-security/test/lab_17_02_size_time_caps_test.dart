import 'dart:async';

import 'package:test/test.dart';
import 'package:m17_security/lab_17_02_size_time_caps.dart';

void main() {
  test('readCapped ok', () async {
    expect(await readCapped(Stream.fromIterable(['ab', 'c']), maxBytes: 10), 'abc');
  });

  test('readCapped overflow', () async {
    expect(
      () => readCapped(Stream.fromIterable(['abcdef']), maxBytes: 3),
      throwsA(isA<StateError>()),
    );
  });

  test('timeCapped', () async {
    expect(
      () => timeCapped(Future.delayed(const Duration(milliseconds: 50), () => 1),
          const Duration(milliseconds: 1)),
      throwsA(isA<TimeoutException>()),
    );
  });
}
