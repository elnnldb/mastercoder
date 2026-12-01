import 'package:test/test.dart';
import 'package:m14_xp_testing/lab_14_01_tdd_kata.dart';

void main() {
  test('fizzBuzz rules', () {
    expect(fizzBuzz(1), '1');
    expect(fizzBuzz(3), 'Fizz');
    expect(fizzBuzz(5), 'Buzz');
    expect(fizzBuzz(15), 'FizzBuzz');
  });

  test('range', () {
    expect(fizzBuzzRange(1, 5), ['1', '2', 'Fizz', '4', 'Buzz']);
  });
}
