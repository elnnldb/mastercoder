# 16 — Toolchain & Pub (expert floor)

The toolchain is part of the product: constraints, AOT/JIT, analyzer discipline.

## Mental model

```
pubspec → SDK + deps graph
JIT → fast iterate; AOT → ship
lints → encode team taste as errors
```

## Do This

1. Read this lesson; recite SDK vs deps vs lints roles.
2. Study `16-01` and `16-03` implementations; read `16-02` Answers as the reference memo.
3. `./scripts/run-lab.sh 16-01` → `16-02` → `16-03` — expect green.
4. Sketch a pubspec map and which fields `readSdkConstraint` / `readDeps` touch.
5. **HARD MODE:** blank Dart bodies; rewrite `16-02` Answers from memory after 48h; rebuild until green.

## What You Should See

- `16-01` returns `'^3.3.0'` and dep names including `http` / `path`.
- `16-02` test passes because `## Answers` has real content (>40 chars).
- `16-03` recommended set enables the three starter rules; enable/disable is immutable.

## Explanation (hardcore depth)

Pub is a graph solver: fictional SDK lower bounds and sloppy constraints break the next CI machine. JIT (`dart run`) optimizes the edit loop; AOT (`dart compile exe`) optimizes cold start and deploy surface. Isolates do not erase spawn cost under AOT — they still need heaps. Lints are policy-as-code: `recommended()` is a floor; chain `enable` / `disable` deliberately instead of silent ignores.

## Common Mistakes

- Lower SDK bound you never test in CI.
- Shipping CLI via JIT “because it works on my laptop.”
- Disabling `avoid_print` globally instead of one documented exception.
- Empty `## Answers` — the written kata is the lab.

## Extra Credit / Hard Mode

- Run `dart pub outdated` on a real package and classify each bump (major risk?).
- Add a fourth recommended lint and justify it in TRACK.
- Time cold start of `dart run` vs `dart compile exe` for a tiny CLI.

## Checkpoint (answer aloud)

1. What breaks if your lower SDK bound is fictional?
2. When is JIT preferred over AOT?
3. Why immutable `LintSet.enable` instead of mutating a shared set?


## Diagram

```text
pubspec.yaml ──▶ pub get ──▶ .dart_tool
  analyze · format · test · compile
```

## Labs

- `16-01` — pubspec deps / SDK
- `16-02` — AOT vs JIT decisions (markdown)
- `16-03` — Lints / analyzer

```bash
./scripts/run-lab.sh 16-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
