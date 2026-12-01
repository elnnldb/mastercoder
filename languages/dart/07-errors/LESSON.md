# 07 — Errors & Result (expert floor)

Exception = expected failure path. Error = program bug. Result = explicit success/failure without throwing.

## Mental model

```
throw Exception → catch at boundaries
Error / assert → fix the code
Result<T,E> → make failure part of the type
```

## Do This

1. Read `lab_07_01` … `lab_07_04` headers (WHY / WORKED EXAMPLE).
2. Run `./scripts/run-lab.sh 07-01` then `07-02`, `07-03`, `07-04` — expect green.
3. Trace: where does HTTP status appear — domain or `toApi`?
4. HARD MODE: wipe bodies; rebuild blind until green.

## What You Should See

```
Running 07-errors :: lab_07_01_exception_vs_error_test.dart
All tests passed!
```

`07-01`: Exception vs Error vs other. `07-02`: Ok/Err parse + map. `07-03`: depth 2. `07-04`: 404/409/500.

## Explanation (hardcore depth)

**Exception vs Error (07-01):** `Exception` is recoverable ("not found"). `Error`
(`StateError`, `ArgumentError`, asserts) means the program is wrong — catching it
in business logic papers over bugs. Classification feeds metrics: count exceptions,
page on unexpected Errors.

**Result (07-02):** Sealed `Ok`/`Err` + `when` forces both arms. Parsers return
`Result` instead of throwing so call sites stay total. `mapOk` is the functor —
errors skip the transform.

**Cause chains (07-03):** Each layer wraps with context and keeps `cause`. Depth
walks `AppException.cause` links for logging / Sentry fingerprints. Zones still
matter for *escaped* async errors, but prefer wrap-at-boundary over relying on zones.

**Boundary mapping (07-04):** Domain speaks codes; transport speaks status. Map
once at the edge. Putting `status` fields on domain types couples you to HTTP forever.

## Common Mistakes

- `catch (e) {}` swallowing Errors.
- Using exceptions for expected parse failures in hot paths (prefer Result).
- Logging only `e.toString()` and dropping the cause chain.
- Mapping HTTP status deep inside domain services.
- String-matching error messages instead of typed codes.

## Extra Credit / Hard Mode

- Add `Result.flatMap` and parse → validate as a pipeline.
- Walk causes and produce a single ops-facing breadcrumb string.
- 48h wipe: rebuild all four labs from signatures + tests only.

## Checkpoint (answer aloud)

1. Is "user not found" an Exception or an Error?
2. Where should HTTP status mapping live?
3. What does `mapOk` do to an `Err`?


## Diagram

```text
Ok(value) ──▶ continue
  Err(e)   ──▶ match / recover / bubble
  panic/throw only for bugs, not expected paths
```

## Labs

- `07-01` — Exception vs Error
- `07-02` — Typed Result
- `07-03` — Cause chains / Zone
- `07-04` — Boundary mapping

```bash
./scripts/run-lab.sh 07-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
