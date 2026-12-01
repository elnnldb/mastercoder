# 09 — Metaprogramming (expert floor)

Metaprogramming in Dart = annotations + codegen (build_runner), not runtime mirrors.

## Mental model

```
annotation → data for generators
build_runner → generate *.g.dart
mirrors → mostly YAGNI / tree-shake hostile
```

## Do This

1. Read `lab_09_01` (Dart) and written katas `09-02`, `09-03` (`## Answers`).
2. Run `./scripts/run-lab.sh 09-01` then `09-02`, `09-03` — expect green.
3. Explain aloud why AOT rejects casual `dart:mirrors` use.
4. HARD MODE: wipe `annotationFor` / `hasTodo`; rewrite 09-02/09-03 answers from memory in 48h.

## What You Should See

```
Running 09-codegen :: lab_09_01_annotations_test.dart
All tests passed!
```

`09-01`: JsonKey lookup + Todo detection. `09-02`/`09-03`: smoke tests confirm `## Answers` length > 40.

## Explanation (hardcore depth)

**Annotations (09-01):** Const annotation classes are inert data. Generators
(or a teaching registry) map symbol → annotation. Runtime reflection is not
required. Keep annotations documentary and stable — they are public API for your
builder's contract.

**Codegen sketch (09-02):** `build.yaml` wires builders to inputs and extensions.
Ecosystems (`json_serializable`, `freezed`, router/DI generators) emit `*.g.dart`
(and friends). Commit policy is a product decision: libraries usually commit
outputs; apps may generate in CI if every pipeline runs `build_runner`. Colliding
extensions break the asset graph — one output path, one writer.

**Mirrors YAGNI (09-03):** `dart:mirrors` blocks tree-shaking and is unavailable
or crippled on many AOT targets (Flutter release, `dart compile exe`). Features
people want from mirrors (DI scan, reflective JSON) are better as explicit code
or build-time generators. Reserve mirrors for JIT-only internal tools.

## Common Mistakes

- Inventing a mini-mirror framework instead of a function or generator.
- Two builders emitting the same `.g.dart` path.
- Shipping packages that require consumers to run your builder without documenting it.
- Putting non-const / non-deterministic logic in annotations.
- Using mirrors in Flutter release builds and discovering it in QA.

## Extra Credit / Hard Mode

- Sketch a `Builder` `buildExtensions` map for `.dart` → `.api.dart`.
- Replace a reflective “auto JSON” helper with a handwritten `toJson` — time yourself.
- 48h wipe: rebuild 09-01 and rewrite both markdown Answers blind.

## Checkpoint (answer aloud)

1. Why are mirrors hostile to AOT/tree-shaking?
2. What belongs in an annotation vs a config file?
3. Commit `*.g.dart` or generate in CI — which did you pick and why?


## Diagram

```text
annotations ──▶ build_runner ──▶ generated *.g.dart
  part files · serializers · freezed unions
```

## Labs

- `09-01` — Annotations
- `09-02` — build_runner / codegen sketch
- `09-03` — mirrors YAGNI kata

```bash
./scripts/run-lab.sh 09-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
