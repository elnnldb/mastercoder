import 'package:test/test.dart';
import 'package:m12_xp_engineering/lab_12_01_tdd_widget.dart';
void main() {
  test('12-01', () {
    expect(badgeLabel(0), '');
    expect(badgeLabel(3), '3');
    expect(badgeLabel(99), '99');
    expect(badgeLabel(100), '99+');
  });
}
