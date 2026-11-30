/// Lab 01-02 — Mixins & on-clauses
///
/// **WHY:** Mixins compose orthogonal behavior without deep inheritance.
/// `on` clauses encode the required superclass so you cannot slap `Flyer` on
/// a `Stone` and ship nonsense. Runtime type checks still need `is` when APIs
/// accept the base type.
///
/// **WORKED EXAMPLE:** `Duck()..fly(10)` → `altitude == 10`; `swim()` ok;
/// `canFly(Duck())` → `true`; `canFly(Dog())` → `false`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

abstract class Animal {
  String speak();
}

mixin Flyer on Animal {
  int altitude = 0;
  void fly(int meters) {
    altitude = meters;
  }
}

mixin Swimmer on Animal {
  void swim() {
    // Capability marker for the drill — side-effect free is fine.
  }
}

class Duck extends Animal with Flyer, Swimmer {
  @override
  String speak() => 'quack';
}

class Dog extends Animal {
  @override
  String speak() => 'woof';
}

/// Return true if [a] can fly (has Flyer).
bool canFly(Animal a) {
  return a is Flyer;
}
