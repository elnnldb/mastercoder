# 10 — Libraries & Packages (expert floor)

Libraries are Dart's privacy boundary — not classes.

## Mental model

```
_foo → library-private
export → public barrel
part/part of → one library, many files
```

## Do This

1. Read `lib/lab_10_01_privacy.dart`, `lab_10_02_exports.dart`, `lab_10_03_part_of.dart` (+ part).
2. Run `./scripts/run-lab.sh 10-01` then `10-02`, `10-03` — expect green (reference filled).
3. Trace: who can call `_secretPrefix`? What does `export … show` hide?
4. HARD MODE: wipe function bodies; rebuild blind until green.

## What You Should See

```
Running 10-libraries :: lab_10_01_privacy_test.dart
All tests passed!
```

Same for `10-02` (`alphabeta` barrel) and `10-03` (`hypotenuseSquared(3,4)==25`).

## Explanation (hardcore depth)

Privacy is **per library file set**, not per class. A `_Private` class in `lib/foo.dart`
is invisible to `test/foo_test.dart` because tests are a different library — even if
you import `foo.dart`. Same-library helpers (`debugSecret`) can still call `_` members;
that is intentional for tests that import the *public* API which re-exposes a thin
debug surface.

Export barrels (`lab_10_02`) define SemVer. Putting implementation under `lib/src/`
and exporting only stable symbols (`show betaPublic`) prevents consumers from
depending on `betaSecret`. Accidental `export 'src/everything.dart'` is how packages
get stuck supporting internals forever.

`part` / `part of` (`lab_10_03`) is one library split across files — `_sq` in the part
is usable from the main library file. It is **not** a substitute for packages or
dependency injection. Prefer separate libraries + public APIs unless codegen or a
true single-library split demands parts.

## Common Mistakes

- Assuming `_field` on a class is private to that class across files (it is not).
- Exporting all of `src/` “for convenience.”
- Using `part` to share code between unrelated features instead of a real library.
- Writing tests that reach into `_` via `part of` hacks instead of testing public API.

## Extra Credit / Hard Mode

- Draw the library graph for 10-02: which symbols are importable from the barrel?
- After green: delete `publicGreeting` / `barrelSmoke` / `hypotenuseSquared` bodies;
  re-implement in 48h without scrolling the reference.
- Add a deliberate `hide` export and prove a test cannot call the hidden name.

## Checkpoint (answer aloud)

1. Can a test in `test/` call a `_Private` class declared in `lib/` without exporting a public factory?
2. When is `part` justified vs a separate library under `lib/src/`?
3. Why does `export … show betaPublic` matter for SemVer?


## Diagram

```text
lib/
  src/ (private)   export barrel
package:foo ──▶ import ──▶ public API only
```

## Labs

- `10-01` — Library privacy (_)
- `10-02` — Export barrels
- `10-03` — part / part of discipline

```bash
./scripts/run-lab.sh 10-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
