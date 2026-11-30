import 'package:test/test.dart';
import 'package:m11_architecture_solid/lab_11_03_isp.dart';

void main() {
  test('ISP shout uses Reader only', () {
    final s = MemoryStore()..write('ada');
    expect(shout(s), 'ADA');
  });
}
