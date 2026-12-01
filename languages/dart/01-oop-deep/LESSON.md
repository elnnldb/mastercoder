# 01 — OOP Deep (expert floor)

Dart OOP is not Java cosplay — factories, mixins-with-`on`, extensions, and sealed types are the real power tools.

## Mental model

```
generative / named / factory / redirecting constructors
mixin on Super → only apply to subtypes of Super
extension → static dispatch sugar, not virtual
sealed → exhaustive switch in the same library
```

## Do This

1. Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**).
2. Implement constructors, mixins, extensions, and sealed switches to match the tests.
3. Run:

```bash
./scripts/run-lab.sh 01-01
./scripts/run-lab.sh 01-02
./scripts/run-lab.sh 01-03
./scripts/run-lab.sh 01-04
```

4. Add a third sealed subtype temporarily — confirm the analyzer demands new switch arms.

## What You Should See

- Empty `UserId` throws `ArgumentError`; `parse` trims + lowercases.
- `Duck` gains `fly`/`swim` via mixins; `Dog` fails `canFly`.
- Extension methods feel like instance methods but dispatch statically.
- `area` / `describe` compile without `default` because `Shape` is sealed in-library.

## Explanation (hardcore depth)

**Generative constructors** always create a new instance and can enforce invariants in the body (`ArgumentError` on empty id). **Factories** may return cached instances, subtypes, or preprocess input (`trim`/`toLowerCase`) before calling a generative constructor. **Named** constructors document intent (`UserId.system`). **Redirecting** constructors (`Cache.memory() : this()`) are aliases — zero duplicated logic.

**Mixins** compose orthogonal capabilities. `mixin Flyer on Animal` means only subtypes of `Animal` may `with Flyer`. That is a compile-time capability constraint, not documentation. Linearization order matters when two mixins collide — keep mixins tiny.

**Extensions** are static sugar resolved at the static type of the receiver. They are **not** virtual; you cannot override an extension via subclassing. Use them for UX APIs on types you do not own; keep core domain methods on types you own.

**Sealed classes** restrict subtypes to the same library. A `switch` on a sealed type is exhaustive without `default` — adding a subtype is a **breaking compile** across every switch. That is the Dart ADT story. Prefer sealed leaves over boolean flags and open hierarchies when the set of cases is closed.

## Common Mistakes

- Putting validation only in a factory while leaving the generative constructor public and unchecked.
- Applying mixins without `on` and discovering nonsense types compile.
- Assuming extension methods participate in dynamic dispatch / overrides.
- Adding `default` / `_` on a sealed switch and silencing the exhaustiveness alarm.
- Giant mixins that secretly depend on each other's fields.

## Extra Credit / Hard Mode

1. Wipe lab bodies; re-type blind in 48h.
2. Convert `Shape` to use pattern bindings only (no `as` casts).
3. Write a factory that returns a cached `UserId` for `'system'` and prove identity with `identical`.

## Checkpoint (answer aloud)

Answer aloud:

1. When is a factory better than a named generative constructor?
2. Why does `mixin M on Animal` reject `class Stone with M`?
3. Are extension methods dynamically dispatched?
4. What breaks if you add a sealed subtype and keep a `_` default arm?


## Diagram

```text
class A extends B implements I with M
  single inheritance · mixins · interfaces
  constructors · factories · const
```

## Labs

- `01-01` — Constructors & factories
- `01-02` — Mixins & on-clauses
- `01-03` — Extensions
- `01-04` — Sealed classes + exhaustive switch

```bash
./scripts/run-lab.sh 01-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
