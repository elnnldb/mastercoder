import 'package:test/test.dart';
import 'package:m08_ffi/lab_08_02_arena.dart';

void main() {
  test('alloc sequential', () {
    final a = Arena(32);
    expect(a.alloc(8), 0);
    expect(a.alloc(8), 8);
    expect(a.used, 16);
  });

  test('overflow + freeAll', () {
    final a = Arena(8);
    a.alloc(8);
    expect(() => a.alloc(1), throwsA(isA<StateError>()));
    a.freeAll();
    expect(a.used, 0);
    expect(a.alloc(4), 0);
  });
}
