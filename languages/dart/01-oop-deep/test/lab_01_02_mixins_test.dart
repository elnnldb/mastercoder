import 'package:test/test.dart';
import 'package:m01_oop_deep/lab_01_02_mixins.dart';

void main() {
  test('duck flies and swims', () {
    final d = Duck();
    d.fly(10);
    expect(d.altitude, 10);
    d.swim();
    expect(d.speak(), 'quack');
  });

  test('canFly', () {
    expect(canFly(Duck()), isTrue);
    expect(canFly(Dog()), isFalse);
  });
}
