# 14 — SIMD whitespace skip sketch

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: chunk classify ASCII whitespace — correctness first.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** SIMD whitespace skip mental model (portable correctness first; no nightly)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  16/32-byte chunk classify (ASCII ws bitmap)
       |
       v
  scalar fallback for remainder -- same result as byte loop
```

## Labs

- `lab_14_01_chunk_classify_ws` — Chunk classify whitespace
- `lab_14_02_skip_ascii_ws_correct` — Skip ASCII whitespace

```bash
make lab 14-01
# or: cargo test -p m14_simd_whitespace_skip_sketch --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m14_simd_whitespace_skip_sketch` or `make lab 14`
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
