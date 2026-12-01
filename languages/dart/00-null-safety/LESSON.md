# 00 — Null Safety & Types (expert floor)

If you cannot predict promotion and null flows without the analyzer, you do not own Dart null safety.

## Mental model

```
T?  →  needs check / ! / ??  →  promoted T in flow
late T → definite assign before read (or LateInitializationError)
records / patterns → structural destructuring + exhaustiveness helpers
```

## Do This

1. Open each `lib/lab_00_*.dart`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Implement against the matching `test/lab_00_*_test.dart` contract — no weakening tests.
3. Run one lab at a time from the `languages/dart` root:

```bash
./scripts/run-lab.sh 00-01
./scripts/run-lab.sh 00-02
./scripts/run-lab.sh 00-03
./scripts/run-lab.sh 00-04
```

4. After green: break a promotion path on purpose, watch the analyzer, then restore.

## What You Should See

- All four labs pass (`All tests passed!`).
- `parsePositive(null)` and bad digits throw `FormatException`, not a raw null crash.
- Uninitialized `late` throws `LateInitializationError` before any happy-path read.
- Records destructure cleanly; pattern `switch` rejects non-int/string without casting soup.

## Explanation (hardcore depth)

Sound null safety is a **type-system guarantee**, not a runtime flag. The analyzer tracks flow: after `if (s == null) return …`, a local `s` is promoted to `String`. **Fields do not promote the same way** — another method (or even the same method after an await) can mutate them. Experts re-bind fields to locals when they need promotion.

`!` is a runtime cast. Every `!` without a proof comment is a production landmine. Prefer early typed throws (`FormatException`, `ArgumentError`) at boundaries so the rest of the function sees non-null types.

`late` / `late final` exist for two-phase init (Flutter `State`, DI graphs). Reading before assign → `LateInitializationError`. Prefer constructor injection when you can. When flow analysis can prove every branch assigns a local, **definite assignment** beats `late` — no runtime check, no foot-gun.

**Records** are anonymous product types: positional `(int, int)` or named `({String name, int age})`. They replace one-off DTO classes for multi-return. **Patterns** (`switch` / destructuring) replace `is`/`as` ladders and pair with sealed types (module 01) for exhaustiveness.

**Typedefs** name function shapes (`Mapper<A,B>`, `Predicate<T>`) so higher-order APIs stay readable and renameable.

## Common Mistakes

- Sprinkling `!` "to silence the analyzer" instead of fixing the null source.
- Expecting field promotion after `if (this.x != null)` — re-read into a local.
- Using `late` for every nullable field instead of modeling real optionality with `T?`.
- Parsing with `int.parse` without guarding null/format — crash vs typed `FormatException`.
- Treating records as Lists — you lose named fields and static shape.

## Extra Credit / Hard Mode

1. Delete every function body in `lab_00_01`–`lab_00_04`. Re-implement **blind** after 48 hours.
2. Write a tiny sealed `Result` and parse with patterns — no `null` return for errors.
3. Force a `LateInitializationError` in a failing test, then redesign `Config` to take required constructor args instead.

## Checkpoint (answer aloud)

Answer aloud (no peeking):

1. Why does field promotion often fail where a local succeeds?
2. When is `late final` justified vs a nullable + assert?
3. What does a record type `(int, String)` buy you over a `List`?
4. Why is `!` a cast, not a proof?


## Diagram

```text
T? maybe ──▶ null check / ! / ?? ──▶ T
  sound null safety: nullable vs non-nullable
  promote after is-check · late for deferred init
```

## Labs

- `00-01` — Sound null safety & promotion
- `00-02` — late & definite assignment
- `00-03` — Records & patterns
- `00-04` — Typedefs & function types

```bash
./scripts/run-lab.sh 00-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
