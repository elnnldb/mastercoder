# 13 — Functional Deep (expert floor)

FP in Dart is pragmatic: compose functions, Option/Result, pure cores.

## Mental model

```
compose / pipe → build pipelines
Option/Result → explicit absence/failure
pure domain → same inputs ⇒ same outputs
```

## Do This

1. Read `13-01` … `13-03` lab headers.
2. Run `./scripts/run-lab.sh 13-01` then `13-02`, `13-03`.
3. On paper: compose vs pipe argument order; map vs andThen nesting.
4. HARD MODE: wipe implementations; rebuild blind in 48h.

## What You Should See

```
All tests passed!
```

compose/pipe both yield `'n=2'`; Option map/andThen preserve Some/None;
emails normalize and invalids drop.

## Explanation (hardcore depth)

**compose / pipe (13-01):** Mathematically identical once applied — only argument
order differs. `pipe` matches how you read ETL steps; `compose` matches math papers.
Name pipelines; avoid opaque six-deep anonymous chains.

**Option (13-02):** `map` never flattens — `Some(f(x))`. `andThen` returns whatever
`f` returns, so you chain fallible steps. Sealed `Option` + switch is idiomatic Dart 3
without bringing an FP framework.

**Pure pipeline (13-03):** `normalizeEmail` has no `print`, no I/O. `normalizeAll`
is map + filter. Put `print` / HTTP at the edge after the pure core returns.

## Common Mistakes

- Swapping compose argument order and "fixing" tests.
- Using `map` when you needed `andThen` (nested `Option<Option<T>>`).
- Putting logging inside "pure" normalize.
- Returning empty string instead of `null` for invalid email (lies about validity).

## Extra Credit / Hard Mode

- Implement `optionGetOrElse` and use it at a boundary.
- Rewrite `normalizeAll` with `optionOf` + fold without `whereType`.
- 48h blind redo of the hardest lab in this module.

## Checkpoint (answer aloud)

1. compose vs pipe — which reads left-to-right for data flow?
2. Where do you put `print` in a pure pipeline?
3. Why does `andThen` exist if you already have `map`?


## Diagram

```text
value ──▶ map ──▶ filter ──▶ fold → result
  pure f(x) · compose g∘f · immutable data
  effects at the edges, not in the core
```

## Labs

- `13-01` — compose / pipe
- `13-02` — Option / Result FP
- `13-03` — Pure domain pipeline

```bash
./scripts/run-lab.sh 13-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
