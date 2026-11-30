import 'package:test/test.dart';
import 'package:m08_ffi/lab_08_03_safe_wrapper.dart';

void main() {
  test('create + address', () {
    final h = NativeHandle.create(42);
    expect(h.address, 42);
  });

  test('free once', () {
    final h = NativeHandle.create(1);
    h.free();
    expect(h.isFreed, isTrue);
    expect(() => h.address, throwsA(isA<StateError>()));
    expect(() => h.free(), throwsA(isA<StateError>()));
  });
}
