import 'package:test/test.dart';
import 'package:m02_generics/lab_02_03_variance.dart';

void main() {
  test('dogsAsAnimals returns dogs typed as animals', () {
    final xs = dogsAsAnimals();
    expect(xs, isNotEmpty);
    expect(xs.first, isA<Dog>());
  });

  test('feed calls consumer', () {
    Animal? seen;
    feed((a) => seen = a, Dog('Rex'));
    expect(seen?.name, 'Rex');
  });

  test('copyDogs is independent list', () {
    final dogs = [Dog('A')];
    final animals = copyDogs(dogs);
    expect(animals.first.name, 'A');
    expect(identical(animals, dogs), isFalse);
  });
}
