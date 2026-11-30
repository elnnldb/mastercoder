import 'package:test/test.dart';
import 'package:m12_xp_engineering/lab_12_02_refactor.dart';
void main() {
  test('12-02', () {
    final l = LegacyLoad();
    expect(l.statusLabel, 'idle');
    l.start();
    expect(l.statusLabel, 'loading');
    l.succeed('x');
    expect(l.statusLabel, 'data:x');
    l.start();
    l.fail();
    expect(l.statusLabel, 'error');
  });
}
