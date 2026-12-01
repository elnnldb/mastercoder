# 16 — Delivery parser bench gate

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: throughput floor + correctness suite gate.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (correctness gate + throughput floor)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  correctness suite --pass--+
                            +--> GATE green
  throughput >= floor ------+
```

## Labs

- `lab_16_01_throughput_floor` — Throughput floor
- `lab_16_02_correctness_suite_gate` — Correctness suite gate

```bash
make lab 16-01
# or: cargo test -p m16_delivery_parser_bench_gate --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m16_delivery_parser_bench_gate` or `make lab 16`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Silent truncate instead of reject / NeedMore.
- Copying bytes when a Span would suffice.
- Changing string escape bytes during “normalize.”
- Accepting unknown SQL/JQL constructs instead of fail-closed.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep lossless claims honest (reject > truncate)?
