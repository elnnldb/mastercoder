import 'package:test/test.dart';
import 'package:m01_oop_deep/lab_01_04_sealed_switch.dart';

void main() {
  test('area', () {
    expect(area(Circle(2)), closeTo(12.566, 0.01));
    expect(area(Rect(3, 4)), 12);
  });

  test('describe', () {
    expect(describe(Circle(1)), startsWith('circle'));
    expect(describe(Rect(1, 2)), startsWith('rect'));
  });
}
