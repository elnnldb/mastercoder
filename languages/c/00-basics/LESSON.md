# 00 — Basics (expert floor)

If you cannot predict promotions, `sizeof`, and control-flow evaluation without
guessing, you do not own C yet.

## Mental model

```
Source → translation unit → object file → linked program
Types have size/alignment; expressions have type + value category
Integer promotions + usual arithmetic conversions happen silently
```

## Rules that matter

1. **`sizeof`** is compile-time for most objects; use it instead of magic numbers.
2. **Integer promotions** lift small types before arithmetic — surprises live here.
3. **Short-circuit** `&&` / `||` skips the right-hand side — side effects may not run.
4. Prefer `stdint.h` fixed widths at API boundaries; `int` for local counters is fine.

## Expert habits

- Print sizes/alignments when porting structs across ABIs.
- Never assume `char` is signed.
- Write the truth table for a boolean expression before nesting ternaries.


## Diagram

```text
source.c ──▶ preprocess ──▶ compile ──▶ assemble ──▶ link ──▶ a.out
  types · control flow · stack frames · calling convention
```

## Labs

- `00-01` — Types, sizeof, promotions
- `00-02` — Control flow & short-circuit

```bash
make lab ID=00-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why can `sizeof(char)` never be anything but 1?
2. What is the type of `'A' + 1` on a typical hosted implementation?
3. Does `0 && printf("x")` call `printf`?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
