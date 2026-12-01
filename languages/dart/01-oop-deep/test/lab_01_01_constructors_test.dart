import 'package:test/test.dart';
import 'package:m01_oop_deep/lab_01_01_constructors.dart';

void main() {
  test('rejects empty id', () {
    expect(() => UserId(''), throwsA(isA<ArgumentError>()));
  });

  test('parse trims and lowercases', () {
    expect(UserId.parse('  Ada  ').value, 'ada');
  });

  test('system + memory cache', () {
    expect(UserId.system().value, 'system');
    final c = Cache.memory();
    c.put('a', '1');
    expect(c.get('a'), '1');
  });
}
