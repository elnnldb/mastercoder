# 02 — Generics (expert floor)

Generics are how you keep algorithms DRY without lying about types. Variance is where people get burned.

## Mental model

```
List<Dog> <: List<Animal>     (covariant generics — sound for reads, dangerous for writes)
void Function(Animal) <: void Function(Dog)   (contravariant params)
```

## Do This

1. Read each lab's **WHY** and **WORKED EXAMPLE**.
2. Implement bounds, generic methods, variance drills, and typedef converters.
3. Run:

```bash
./scripts/run-lab.sh 02-01
./scripts/run-lab.sh 02-02
./scripts/run-lab.sh 02-03
./scripts/run-lab.sh 02-04
```

4. Intentionally write `List<Animal> a = <Dog>[]; a.add(Animal('x'));` in a scratch file — feel the runtime failure.

## What You Should See

- `maxOf` works for `int` and `String` via `Comparable` bounds.
- `zip` truncates to the shorter list; empty `firstOrNull` is null.
- `dogsAsAnimals` returns dogs typed as animals; `copyDogs` is a fresh list.
- `readN` throws `FormatException` when `'n'` is missing.

## Explanation (hardcore depth)

**Bounds** (`T extends Comparable<T>`) are capability documents for the type checker. Without them, the body cannot call `compareTo`. Prefer the tightest bound that the algorithm needs.

**Generic methods** often beat making the whole class generic. `firstOrNull` / `zip` / `id` stay free functions so inference picks `T` from arguments at each call site. Class-level `T` is for state that must agree across members.

**Variance:** Dart generics are **covariant** for usability (`List<Dog>` is a `List<Animal>`). Reads are fine; **writes** can heap-pollute and throw at runtime. Safe pattern: copy/map into a new `List<Animal>` instead of sharing the covariant backing store. **Function types** are contravariant in parameter position: a `void Function(Animal)` can accept a `Dog` — consumers of wider types are subtypes of consumers of narrower types.

**Typedefs** (`JsonMap`, `Converter<A,B>`) name edge shapes. Decode `Object?` JSON **at the boundary** into typed models; do not let maps of unknowns wander into domain code.

## Common Mistakes

- Casting `as List<Animal>` and then mutating — classic production crash.
- Putting type params on a class when only one method needs them.
- Using `dynamic` to "fix" variance instead of copying.
- Leaving JSON as `Map<String, dynamic>` deep in the domain.
- Forgetting that `Comparable` bounds need `Comparable<T>`, not raw `Comparable`.

## Extra Credit / Hard Mode

1. Delete bodies; re-implement blind in 48h.
2. Implement a covariant-safe `List<Animal> grow(List<Dog> dogs, Animal extra)` that never shares storage.
3. Explain aloud why `void Function(Dog)` is **not** a subtype of `void Function(Animal)`.

## Checkpoint (answer aloud)

Answer aloud:

1. Why is `List<Animal> animals = <Dog>[]; animals.add(Cat());` a runtime issue?
2. When do you put the type parameter on the method vs the class?
3. Why can you pass `void Function(Animal)` where `void Function(Dog)` is expected?


## Diagram

```text
fn/type <T: Bound>
       │
  caller supplies T ──▶ monomorphize / erase
  variance: producer (out) vs consumer (in)
```

## Labs

- `02-01` — Bounds & type params
- `02-02` — Generic methods
- `02-03` — Covariant/contravariant awareness
- `02-04` — Typedef generics

```bash
./scripts/run-lab.sh 02-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
