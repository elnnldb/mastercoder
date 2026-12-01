import 'package:test/test.dart';
import 'package:m08_ffi/lab_08_01_pointer_struct.dart';

void main() {
  test('round-trip bytes', () {
    final p = PointStruct(1.5, -2.0);
    final back = PointStruct.fromBytes(p.toBytes());
    expect(back.x, 1.5);
    expect(back.y, -2.0);
  });

  test('offset', () {
    expect(offset(const FakePointer(100), 16).address, 116);
  });
}
