import 'package:test/test.dart';
import 'package:m13_platform_channels/lab_13_03_dart_ffi.dart';
void main() {
  test('13-03', () {
    final h = NativeHandle(5);
    expect(safestrlen(h), 5);
    h.free();
    expect(h.freed, isTrue);
    expect(() => safestrlen(h), throwsA(isA<StateError>()));
  });
}
