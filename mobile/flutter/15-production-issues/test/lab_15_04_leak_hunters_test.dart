import 'package:flutter_test/flutter_test.dart';
import 'package:m15_production_issues/lab_15_04_leak_hunters.dart';
void main() {
  test('15-04', () {
    final t = LeakTracker();
    t.track('focus');
    t.track('sub');
    t.untrack('focus');
    expect(t.leaks(), ['sub']);
  });
}
