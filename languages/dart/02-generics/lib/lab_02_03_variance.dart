/// Lab 02-03 — Covariant/contravariant awareness
///
/// **WHY:** Dart's covariant generics are convenient for reads and lethal for
/// writes (`List<Animal> = List<Dog>` then `add(Cat)` → runtime error).
/// Production code copies or maps instead of sharing a covariant backing store.
/// Function parameters are contravariant — a consumer of Animal accepts a Dog.
///
/// **WORKED EXAMPLE:** `dogsAsAnimals().first` is a `Dog`;
/// `feed((a) => …, Dog('Rex'))` sees `'Rex'`;
/// `copyDogs([Dog('A')])` is a new list, not identical to the input.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

class Animal {
  final String name;
  Animal(this.name);
}

class Dog extends Animal {
  Dog(super.name);
}

/// Unsafe-looking but legal: covariant list write risk.
/// Return a List<Animal> that is *actually* a List<Dog> for the drill.
List<Animal> dogsAsAnimals() {
  // Assignment is allowed (covariance). Mutating via Animal API would be unsafe.
  List<Dog> dogs = [Dog('Rex')];
  return dogs;
}

/// Accept a consumer that can handle Animal; call it with a Dog.
void feed(void Function(Animal) consumer, Dog dog) {
  // Contravariance: consumer of Animal is fine with Dog.
  consumer(dog);
}

/// Demonstrate safe copy: map dogs to animals without sharing backing store.
List<Animal> copyDogs(List<Dog> dogs) {
  // New list — identical(animals, dogs) is false.
  return dogs.map<Animal>((d) => d).toList();
}
